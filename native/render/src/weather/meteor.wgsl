// A shooting star: a short bright streak far off on the sky, turned to face the eye and
// to lie along its path as the eye sees it, bright at its head and fading to nothing at its
// tail. Its light is added to the picture and hidden by the land in front of it. Mirrors
// meteors.js; when and where one runs is the rule of `ShootingStars` in rules::weather.
// scene/frame.wgsl and weather.wgsl are put ahead of this by shader_source.rs, and the
// constants in capitals by meteor_renderer.rs.

struct MeteorOutput {
  @builtin(position) clip_position: vec4<f32>,
  // How bright the streak is here before its opacity: 0 at the tail to 1 at the head.
  @location(0) bright: f32,
}

// The four corners of the streak, as a triangle strip.
@vertex
fn vs_main(@builtin(vertex_index) corner: u32) -> MeteorOutput {
  // -0.5 to 0.5 along the streak (the head at +0.5) and across it.
  let at = vec2<f32>(f32(corner & 1u), f32((corner >> 1u) & 1u)) - 0.5;
  let middle = weather.star_place.xyz;
  let sight = normalize(middle - frame.camera_position.xyz);
  let path = weather.star_path.xyz;
  // The path as the eye sees it: what of it lies across the line of sight.
  let along = normalize(path - sight * dot(path, sight));
  let across = cross(sight, along);
  let position = middle + along * (at.x * STREAK_LENGTH) + across * (at.y * STREAK_WIDTH);
  var out: MeteorOutput;
  out.clip_position = frame.view_projection * vec4<f32>(position, 1.0);
  out.bright = at.x + 0.5;
  return out;
}

@fragment
fn fs_main(in: MeteorOutput) -> @location(0) vec4<f32> {
  return vec4<f32>(vec3<f32>(in.bright * weather.star_place.w), 0.0);
}
