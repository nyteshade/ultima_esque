// Things on the land: copies of models, lit by the one lighting function, shadowed, hazed
// like the ground, swaying in the wind, and dissolving from one level of detail to the
// next. `Frame` and the shadow maps come from scene/frame.wgsl, `lit_and_hazed` from
// scene/glossy.wgsl, the placing and the wind from things_shared.wgsl; the constants in
// capitals are written from things_constants.rs.

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(2) position: vec3<f32>,
  // The way the part runs at the point, in the model's own frame: what the grain of wood
  // and bark is laid along. Zero where the part has no direction.
  @location(3) along: vec3<f32>,
  // What the surface is made of.
  @location(4) @interpolate(flat) surface: u32,
  // How much of the copy shows: ThingInstance::fade, with the fading of a thing only a
  // few pixels wide worked in.
  @location(5) @interpolate(flat) fade: f32,
  // Where the point is on the model, in meters from its origin before the copy is turned:
  // what the surface's grain is laid on by.
  @location(6) local: vec3<f32>,
  // The copy's turn, as ThingInstance stores it.
  @location(7) @interpolate(flat) turn: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var out: VertexOutput;
  out.position = corner_place(in, frame.place.xy, frame.wind);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  // The normal as the model has it: the grain is laid on by it, and it is turned with the
  // copy only once the grain has dented it.
  out.normal = in.normal_wind.xyz;
  out.local = in.position * in.place_scale.w;
  out.turn = in.turn_fade.xyz;
  out.surface = in.surface_along.x;
  out.along = corner_along(in);
  out.color = corner_color(in) * select(in.tint_phase.rgb, in.leaf_size.rgb, out.surface == SURFACE_LEAF);

  // How wide the whole thing is on screen, in pixels: it thins out below a few.
  let distance = max(length(in.place_scale.xyz - frame.camera_position.xyz), frame.lens.z);
  let pixels = in.leaf_size.a * frame.viewport.y / (2.0 * frame.lens.y * distance);
  let whole = smoothstep(GONE_BELOW_PIXELS, WHOLE_FROM_PIXELS, pixels);

  // A level fading out (below 0) keeps to the pixels the other leaves, so the two shares
  // are not mixed: whichever is the smaller share shows.
  out.fade = select(min(in.turn_fade.w, whole), in.turn_fade.w, in.turn_fade.w < 0.0 || whole >= 1.0);

  // Nothing of it shows: the corner is put where no triangle is drawn.
  if whole <= 0.0 {
    out.clip_position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }

  return out;
}

// A number from 0 to 1 that differs from each pixel to the next with no pattern the eye
// follows: interleaved gradient noise (Jimenez, "Next Generation Post Processing in Call
// of Duty: Advanced Warfare", 2014), the same the output pass dithers by.
fn pixel_noise(pixel: vec2<f32>) -> f32 {
  return fract(DITHER_SPREAD * fract(dot(pixel, DITHER_WEAVE)));
}

// How much water stands at a point of a soaked surface facing the sky, 0-1: in the hollows
// the stone has settled into, from a slow pattern laid over the map at `on_map` (meters
// east and south), and in its joints (`joint`, from the grain).
fn standing_water(on_map: vec2<f32>, joint: f32) -> f32 {
  let at = on_map / WET_HOLLOW_SPAN;
  let cell = floor(at);
  let within = fract(at);
  let eased = within * within * (3.0 - 2.0 * within);
  // A number for each corner of the hollows' grid, blended across each square of it.
  let a = pixel_noise(cell);
  let b = pixel_noise(cell + vec2<f32>(1.0, 0.0));
  let c = pixel_noise(cell + vec2<f32>(0.0, 1.0));
  let d = pixel_noise(cell + vec2<f32>(1.0, 1.0));
  let hollow = mix(mix(a, b, eased.x), mix(c, d, eased.x), eased.y);
  let pooled = saturate((hollow - WET_HOLLOW_FROM.x) / WET_HOLLOW_FROM.y);

  return max(pooled, joint);
}

// The sky as a still, wet surface at `position` facing along `normal` mirrors it toward the
// eye: the sky's own light where it looks up into it, the haze toward the horizon, each by
// the share a surface mirrors at that angle (`glance_weight`, three.js's Schlick).
fn sky_mirrored(position: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
  let to_eye = normalize(frame.camera_position.xyz - position);
  let mirrored_ray = reflect(-to_eye, normal);
  let facing = saturate(dot(normal, to_eye));
  let weight = glance_weight(facing);
  let share = GLOSS_MIRROR_SHARE * (1.0 - weight) + weight;
  let sky = mix(frame.haze_color.rgb, frame.sky_light.rgb, saturate(mirrored_ray.y * 2.0));

  return sky * share * cloud_light(position);
}

// What a window pane at `position` facing along `normal` mirrors toward the eye from the
// street. Glass is smooth, so it mirrors as still water does, by the same share at each
// angle: the sky where the mirrored ray looks up into it, the haze at the horizon, and,
// where it looks down, the ground and the walls across the street, lit as the ground
// light lights them. A pane faced squarely shows little of it; one seen along a street
// shows the sky bright in it.
fn pane_mirrored(position: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
  let to_eye = normalize(frame.camera_position.xyz - position);
  let mirrored_ray = reflect(-to_eye, normal);
  let facing = saturate(dot(normal, to_eye));
  let weight = glance_weight(facing);
  let share = GLOSS_MIRROR_SHARE * (1.0 - weight) + weight;
  let above = mix(frame.haze_color.rgb, frame.sky_light.rgb, saturate(mirrored_ray.y * 2.0));
  let below = mix(frame.haze_color.rgb, frame.ground_light.rgb, saturate(-mirrored_ray.y * 4.0));
  let seen = select(below, above, mirrored_ray.y >= 0.0);

  return seen * share * cloud_light(position);
}

// The colour of a point of a thing: its own colour under its surface's grain, lit,
// shadowed and hazed. `front` is whether the triangle is seen from its outer side; `dx`
// and `dy` are how `in.local` changes to the next pixel right and down.
fn shaded(in: VertexOutput, front: bool, dx: vec3<f32>, dy: vec3<f32>) -> vec4<f32> {
  // A sheet is seen from both sides, and is lit on the side that is looked at. A leaf is
  // the exception: its normal is not its own face's but leans out of its crown
  // (models/src/prop/tree/foliage.rs), so that the crown is lit as one round mass, and it
  // is the same seen from either side.
  let leaf = in.surface == SURFACE_LEAF;
  var normal = normalize(in.normal) * select(-1.0, 1.0, front || leaf);
  let roughness = SURFACE_ROUGHNESS[min(in.surface, u32(SURFACE_ROUGHNESS_COUNT) - 1u)];
  var color = in.color;
  var glow = vec3<f32>(0.0);
  let haze = haze_at(in.position);
  // How much the point lies in a joint of its surface's grain, 0-1, where water stands.
  var joint = 0.0;

  // The grain shows only where the surface has one and the haze has not hidden it; where
  // a whole repeat of it falls inside one pixel it is its own mean gray.
  if SURFACE_HAS_GRAIN[min(in.surface, u32(SURFACE_HAS_GRAIN_COUNT) - 1u)] > 0.5 && haze < 1.0 {
    let grain = grain_along(in.surface, in.local, normal, in.along, dx, dy);

    color *= grain.gray;
    joint = saturate((1.0 - grain.gray) * WET_JOINT_GAIN);

    // The relief leans the normal against the slope, along the surface only. A leaf's
    // normal is its crown's and takes none.
    if !leaf {
      normal = normalize(normal - (grain.slope - normal * dot(grain.slope, normal)));
    }
  }

  var outward = turned(in.turn, normal);
  var rough = roughness;

  // Rain darkens what it falls on (a roof, a street's flags, a stone wall, thatch) and
  // gives it a sheen as it does the ground (rules::wet_ground), as far as it faces the sky
  // (models::Surface::wets_in_rain). A floor under cover is a surface of its own and never
  // wet, and nothing inside a room near the camera is either.
  let rained_on = SURFACE_WETS[min(in.surface, u32(SURFACE_WETS_COUNT) - 1u)] > 0.5;

  if rained_on && room_of_surface(in.position, outward) < 0 {
    let soaked = wetness();
    let wet = soaked * max(outward.y, 0.0);

    color *= 1.0 - WET_DARKER * wet;
    rough -= WET_SMOOTHER * wet;

    // Water stands in the hollows and the joints of a soaked surface that faces the sky:
    // darker stone under it, still and smooth on top, level whatever the grain's relief,
    // and mirroring the sky. The wet film between mirrors a little of it.
    let level = turned(in.turn, normalize(in.normal));
    let pooled = standing_water(frame.place.xy + in.position.xz, joint)
      * smoothstep(WET_POOLS_FROM.x, WET_POOLS_FROM.y, soaked)
      * smoothstep(WET_LEVEL_FROM.x, WET_LEVEL_FROM.y, level.y);

    color *= 1.0 - WET_POOL_DARKER * pooled;
    rough = mix(rough, WET_POOL_ROUGHNESS, pooled);
    outward = normalize(mix(outward, level, pooled));
    glow += sky_mirrored(in.position, outward) * (pooled + WET_FILM_MIRRORS * wet * (1.0 - pooled));
  }

  // A pane seen from inside a room near the camera shows the day beyond it or the dark;
  // from the street, dark glass by day and, with a lamp behind it, warm light after dark,
  // each mirroring the sky and the street.
  let glass = in.surface == SURFACE_LIT_GLASS || in.surface == SURFACE_GLASS;
  let from_inside = glass && room_holding(frame.camera_position.xyz) >= 0;

  if from_inside {
    color = mix(ROOM_PANE_NIGHT, ROOM_PANE_DAY, frame.cloud_reach.w);
  } else if in.surface == SURFACE_LIT_GLASS {
    color = frame.lamp.rgb;
    glow = FLAME_COLOR * frame.lamp.a + pane_mirrored(in.position, outward);
  } else if in.surface == SURFACE_GLASS {
    color = frame.lamp.rgb;
    glow = pane_mirrored(in.position, outward);
  } else if in.surface == SURFACE_WATER {
    // Water in a basin, a trough or a well, and the water falling from a fountain: dark
    // where it is seen into, with the sky and the street mirrored over it by the share
    // the angle gives, as glass mirrors them. Painted bright and lit as paint is, it read
    // as blue plaster.
    color *= WATER_SEEN_INTO;
    glow = pane_mirrored(in.position, outward);
  } else if in.surface == SURFACE_GLOW {
    // What gives its own light is as bright as it is painted, whatever falls on it.
    glow = in.color;
    color = vec3<f32>(0.0);
  }

  let lit = lit_and_hazed(
    color,
    rough,
    edge_roughness_of(outward),
    in.position,
    outward,
    outward,
  );

  return vec4<f32>(lit + glow * (1.0 - haze), 1.0);
}

// A thing that shows whole. Nothing is left out here, so the GPU can tell which of its
// pixels are hidden before any is shaded: in a forest most are.
@fragment
fn fs_whole(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  return shaded(in, front, dpdx(in.local), dpdy(in.local));
}

// A thing changing level, or only a few pixels wide, which shows on a share of its
// pixels: the level fading in on those under its share, the one fading out on the rest.
@fragment
fn fs_fading(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  // Taken before any pixel is left out, while every pixel still has its neighbours.
  let dx = dpdx(in.local);
  let dy = dpdy(in.local);

  if in.fade < 1.0 {
    let noise = pixel_noise(in.clip_position.xy);

    if (in.fade >= 0.0 && noise >= in.fade) || (in.fade < 0.0 && noise < 1.0 + in.fade) {
      discard;
    }
  }

  return shaded(in, front, dx, dy);
}
