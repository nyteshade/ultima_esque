// What stands in front of the dome and the stars: the haze at the horizon, the sun's glow
// and disc, the moon at its phase, and the overcast. Drawn last, laid over what is there.
// sky.wgsl is put ahead of this by shader_source.rs.

// A ray this nearly at right angles to a body, or pointing away from it, does not reach
// the flat face the body is drawn on: the cosine of the angle between them.
const BARELY_TOWARD: f32 = 0.0001;

// How far off a body's middle a ray that does not reach its face counts as being, in
// shares of the dome's radius: further than any body is wide.
const NOWHERE_NEAR: f32 = 1000000.0;

// The colour so far and how much of what is behind it is hidden, 0-1.
struct Layers {
  color: vec3<f32>,
  cover: f32,
}

// Lays `color` over the layers so far, hiding `opacity` of them.
fn laid_over(under: Layers, color: vec3<f32>, opacity: f32) -> Layers {
  return Layers(mix(under.color, color, opacity), mix(under.cover, 1.0, opacity));
}

// How thick the haze is `down` the ring from its top (0-1): the stops of the browser
// version's haze picture, fading straight from each to the next.
fn haze_thickness(down: f32) -> f32 {
  var stops = HAZE_STOPS;
  var thickness = stops[0].y;

  for (var stop = 1; stop < HAZE_STOPS_COUNT; stop++) {
    if down >= stops[stop - 1].x {
      let span = max(stops[stop].x - stops[stop - 1].x, BARELY_TOWARD);

      thickness = mix(stops[stop - 1].y, stops[stop].y, saturate((down - stops[stop - 1].x) / span));
    }
  }

  return thickness;
}

// How strong the glow is `out` from its middle (0-1 of its radius): the stops of the
// browser version's glow picture.
fn glow_strength(out: f32) -> f32 {
  var stops = GLOW_STOPS;
  var strength = stops[0].y;

  for (var stop = 1; stop < GLOW_STOPS_COUNT; stop++) {
    if out >= stops[stop - 1].x {
      let span = max(stops[stop].x - stops[stop - 1].x, BARELY_TOWARD);

      strength = mix(stops[stop - 1].y, stops[stop].y, saturate((out - stops[stop - 1].x) / span));
    }
  }

  return strength;
}

// The haze: a ring round the horizon, solid at and below eye level and thinning to nothing
// a little way up the sky. How much of it a ray passes through, 0-1.
fn haze_on(ray: vec3<f32>) -> f32 {
  let level = max(length(ray.xz), BARELY_TOWARD);
  // Where the ray meets the ring, as a height in shares of the dome's radius.
  let height = BAND_RADIUS * ray.y / level;
  let down = (BAND_CENTER + BAND_HEIGHT * 0.5 - height) / BAND_HEIGHT;

  return select(0.0, haze_thickness(down), down >= 0.0 && down <= 1.0);
}

// Where a ray meets the flat face a body is drawn on: how far across and up the face from
// its middle, in shares of the dome's radius; NOWHERE_NEAR for a ray that misses it.
fn on_face(ray: vec3<f32>, body: vec3<f32>) -> vec2<f32> {
  let toward = dot(ray, body);
  let level = normalize(cross(body, vec3<f32>(0.0, 1.0, 0.0)));
  let upright = cross(level, body);
  let at = vec2<f32>(dot(ray, level), dot(ray, upright)) * (BODY_DISTANCE / max(toward, BARELY_TOWARD));

  return select(vec2<f32>(NOWHERE_NEAR), at, toward > BARELY_TOWARD);
}

// The moon's colour at a place on its picture (0-1 across and down): pale, with a few
// darker seas, blended in the encoded colours as the canvas it is painted on blends them.
fn moon_color(on_picture: vec2<f32>) -> vec3<f32> {
  var seas = MOON_SEAS;
  var encoded = MOON_LIT_ENCODED;

  for (var sea = 0; sea < MOON_SEAS_COUNT; sea++) {
    if distance(on_picture, seas[sea].xy) < seas[sea].z {
      encoded = mix(encoded, MOON_SEA_ENCODED, MOON_SEA_OPACITY);
    }
  }

  return decoded(encoded);
}

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let ray = view_ray(in.across_and_up);
  let haze = haze_on(ray);
  var layers = Layers(vec3<f32>(0.0), 0.0);

  // Under heavy cloud the haze sits in front of the overcast instead, further down.
  if sky.band.a < 0.5 {
    layers = laid_over(layers, sky.band.rgb, haze);
  }

  // The sun: a glow that is added to whatever is there, then the disc over it.
  let from_sun = length(on_face(ray, sky.sun.xyz));
  // How far the distance from the middle changes to the next pixel: the width a disc's
  // edge is softened over. Where a ray turns away from the body, the distance leaps from
  // the face to NOWHERE_NEAR between two pixels; a disc is never softened over more than
  // its own radius, or that leap would draw a line of half a disc right across the sky.
  let sun_edge = min(fwidth(from_sun), DISC_RADIUS);

  if sky.sun.w > 0.5 {
    let disc = 1.0 - smoothstep(DISC_RADIUS - sun_edge, DISC_RADIUS + sun_edge, from_sun);

    layers.color += sky.glow.rgb * glow_strength(from_sun / GLOW_RADIUS)
      * select(0.0, 1.0, from_sun < GLOW_RADIUS);
    layers = laid_over(layers, DISC_COLOR, disc);
  }

  // The moon: -1 to 1 across and up its disc.
  let on_disc = on_face(ray, sky.moon.xyz) / (MOON_SIDE * 0.5 * MOON_DISC_SHARE);
  let from_middle = length(on_disc);
  // Positive on the side of the lit limb.
  let limb_side = on_disc.x * sky.moon_face.y;
  // Negative inside the ellipse the shadow's edge is half of, positive outside.
  let half_width = max(sky.moon_face.x, BARELY_TOWARD);
  let outside_ellipse = length(vec2<f32>(on_disc.x / half_width, on_disc.y)) - 1.0;
  let disc_edge = min(fwidth(from_middle), 1.0);
  let limb_edge = fwidth(limb_side);
  let ellipse_edge = fwidth(outside_ellipse);

  if sky.moon.w > 0.5 {
    let in_disc = 1.0 - smoothstep(1.0 - disc_edge, 1.0 + disc_edge, from_middle);
    let on_limb_side = smoothstep(-limb_edge, limb_edge, limb_side);
    let in_ellipse = 1.0 - smoothstep(-ellipse_edge, ellipse_edge, outside_ellipse);
    // A crescent is the limb's half less the ellipse; a gibbous moon is the two together.
    let lit = select(
      max(on_limb_side, in_ellipse),
      min(on_limb_side, 1.0 - in_ellipse),
      sky.moon_face.z > 0.5,
    );
    // Its picture: 0 to 1 across and down, the disc a little smaller than the picture.
    let on_picture = vec2<f32>(on_disc.x, -on_disc.y) * (MOON_DISC_SHARE * 0.5) + 0.5;

    layers = laid_over(layers, moon_color(on_picture), in_disc * lit);
  }

  layers = laid_over(layers, sky.veil.rgb, sky.veil.a);

  if sky.band.a >= 0.5 {
    layers = laid_over(layers, sky.band.rgb, haze);
  }

  // Colour already weighed by its cover: the blend adds it to what the cover leaves.
  return vec4<f32>(layers.color, layers.cover);
}
