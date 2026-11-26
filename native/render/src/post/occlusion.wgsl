// Soft shadow where surfaces crowd together, worked out at half the picture's size from how
// far ahead each point is (occlusion_depth.wgsl): for each point, how much of the sky's light its surroundings within a short
// reach let through. The method is three.js's GTAONode (ground-truth ambient occlusion: a
// few slices through the point, the horizon found along each to either side, and the light
// between the two horizons added up in closed form), which is what the browser version's
// post.js uses.
// scene/frame.wgsl and whole_picture.wgsl are put ahead of this by shader_source.rs, and
// the constants in capitals that are not declared here by occlusion_pass.rs (from
// rules::post and three.js's GTAONode.js).

// How far ahead of the camera the surface at each point is, in meters, at the size this
// pass draws at. 0 where there is only sky.
@group(1) @binding(0) var ahead_of_camera: texture_2d<f32>;

// The figures of interleaved gradient noise (Jimenez 2014), which gives every pixel its own
// turn of the slices and its own start along them, so that the few slices of neighbouring
// pixels differ and blend. Same values as `interleavedGradientNoise` in three.js.
const NOISE_SCALE: f32 = 52.9829189;
const NOISE_WEIGHTS: vec2<f32> = vec2<f32>(0.06711056, 0.00583715);

// A second pixel offset for the noise that sets the start along each slice, so that it is
// not the same number as the turn: any offset that is not a whole multiple of the pattern.
const NOISE_SECOND_PIXEL: vec2<f32> = vec2<f32>(47.0, 17.0);

// A length shorter than this, in meters, is not divided by.
const SHORTEST_LENGTH: f32 = 0.0001;

fn noise_at(pixel: vec2<f32>) -> f32 {
  return fract(NOISE_SCALE * fract(dot(pixel, NOISE_WEIGHTS)));
}

// How far ahead the surface at a pixel is, in meters, held to the picture's edges. 0 for sky.
fn ahead_at(pixel: vec2<i32>) -> f32 {
  let last = vec2<i32>(textureDimensions(ahead_of_camera)) - 1;

  return textureLoad(ahead_of_camera, clamp(pixel, vec2<i32>(0), last), 0).r;
}

// Where the surface at a pixel is, in the camera's own frame: x to its right, y up the
// picture, z toward the eye, in meters. `ahead` is how far ahead of the camera it is.
fn place_at(pixel: vec2<i32>, ahead: f32) -> vec3<f32> {
  let at = (vec2<f32>(pixel) + 0.5) / vec2<f32>(textureDimensions(ahead_of_camera));
  let across_and_up = vec2<f32>(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0);

  return vec3<f32>(across_and_up * frame.lens.xy * ahead, -ahead);
}

// The pixel a place in the camera's frame is seen at.
fn pixel_of(place: vec3<f32>) -> vec2<i32> {
  let across_and_up = place.xy / (frame.lens.xy * -place.z);
  let at = vec2<f32>(across_and_up.x * 0.5 + 0.5, 0.5 - across_and_up.y * 0.5);

  return vec2<i32>(floor(at * vec2<f32>(textureDimensions(ahead_of_camera))));
}

// The better of two estimates of how the surface runs along one axis of the picture: from
// the neighbour whose depth is nearer the point's own, which is the one on the same surface.
fn run(before: vec3<f32>, here: vec3<f32>, after: vec3<f32>) -> vec3<f32> {
  return select(after - here, here - before, abs(before.z - here.z) < abs(after.z - here.z));
}

// The horizon to one side of a slice after looking at one more place along it: raised
// toward that place if it is a surface near enough to count, less so the nearer it is to
// the edge of the reach.
fn horizon_after(
  horizon: f32,
  sample_pixel: vec2<i32>,
  own_pixel: vec2<i32>,
  here: vec3<f32>,
  toward_eye: vec3<f32>,
) -> f32 {
  let size = vec2<i32>(textureDimensions(ahead_of_camera));
  let in_picture = all(sample_pixel >= vec2<i32>(0)) && all(sample_pixel < size);
  let stored = ahead_at(sample_pixel);
  let there = place_at(sample_pixel, stored);
  let between = there - here;
  let far = length(between);
  let rise = dot(toward_eye, between) / max(far, SHORTEST_LENGTH);
  let spent = min(far / OCCLUSION_RADIUS, 1.0);
  let counts = in_picture && stored > 0.0 && any(sample_pixel != own_pixel)
    && abs(between.z) < OCCLUSION_THICKNESS;

  return select(horizon, mix(max(horizon, rise), horizon, spent * spent), counts);
}

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let own_pixel = vec2<i32>(in.clip_position.xy);
  let stored = ahead_at(own_pixel);

  // Nothing but sky here, or ground so far off that the haze has hidden its soft shadow.
  if stored <= 0.0 {
    return vec4<f32>(1.0);
  }

  let here = place_at(own_pixel, stored);
  // Measured from the eye, as the haze is (`haze_at`): `here` is relative to the eye.
  let lost = smoothstep(frame.haze_range.z, frame.haze_range.w, length(here));

  if lost >= 1.0 {
    return vec4<f32>(1.0);
  }

  let toward_eye = normalize(-here);
  let across = run(
    place_at(own_pixel - vec2<i32>(1, 0), ahead_at(own_pixel - vec2<i32>(1, 0))),
    here,
    place_at(own_pixel + vec2<i32>(1, 0), ahead_at(own_pixel + vec2<i32>(1, 0))),
  );
  // Pixels count down the picture, and the camera's y runs up it.
  let up = run(
    place_at(own_pixel + vec2<i32>(0, 1), ahead_at(own_pixel + vec2<i32>(0, 1))),
    here,
    place_at(own_pixel - vec2<i32>(0, 1), ahead_at(own_pixel - vec2<i32>(0, 1))),
  );
  let facing = normalize(cross(across, up));
  let turn = noise_at(in.clip_position.xy) * PI;
  let start = noise_at(in.clip_position.xy + NOISE_SECOND_PIXEL);
  var open = 0.0;

  for (var slice = 0; slice < OCCLUSION_SLICES; slice++) {
    let angle = f32(slice) / f32(OCCLUSION_SLICES) * PI + turn;
    let along = vec3<f32>(cos(angle), sin(angle), 0.0);
    let slice_side = normalize(cross(along, toward_eye));
    let slice_along = cross(slice_side, toward_eye);
    // The surface's normal laid into the slice; its length is how much the slice counts.
    let laid = facing - slice_side * dot(facing, slice_side);
    let weight = length(laid);
    let in_slice = laid / max(weight, SHORTEST_LENGTH);
    let lean_sine = dot(in_slice, slice_along);
    let lean_cosine = clamp(dot(in_slice, toward_eye), 0.0, 1.0);
    let lean = select(-1.0, 1.0, lean_sine >= 0.0) * acos(lean_cosine);
    let level = dot(toward_eye, cross(in_slice, slice_side));
    var horizons = vec2<f32>(level, -level);

    for (var step = 0; step < OCCLUSION_STEPS; step++) {
      // Squared, so the steps crowd toward the point, where what hems it in is.
      let share = (f32(step) + start) / f32(OCCLUSION_STEPS);
      let out = along * (OCCLUSION_RADIUS * share * share);

      horizons.x = horizon_after(horizons.x, pixel_of(here + out), own_pixel, here, toward_eye);
      horizons.y = horizon_after(horizons.y, pixel_of(here - out), own_pixel, here, toward_eye);
    }

    // The light between the two horizons, weighed by the cosine to the surface, in closed
    // form (Jimenez et al., "Practical Real-Time Strategies for Accurate Indirect
    // Occlusion", equation 7). The side that `slice_along` points to is the second one.
    let ahead_horizon = acos(clamp(horizons.y, -1.0, 1.0));
    let behind_horizon = -acos(clamp(horizons.x, -1.0, 1.0));
    let ahead = -cos(ahead_horizon * 2.0 - lean) + lean_cosine + ahead_horizon * 2.0 * lean_sine;
    let behind = -cos(behind_horizon * 2.0 - lean) + lean_cosine + behind_horizon * 2.0 * lean_sine;

    // A half for the integral and a half for the mean of the two sides.
    open += weight * (ahead + behind) * 0.25;
  }

  let kept = clamp(open / f32(OCCLUSION_SLICES), 0.0, 1.0);

  // What the haze has hidden casts no visible shadow.
  return vec4<f32>(mix(kept, 1.0, lost));
}
