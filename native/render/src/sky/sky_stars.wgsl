// The stars: one soft dot each, added to the night sky. sky.wgsl is put ahead of this by
// shader_source.rs. Locations must match StarInstance::ATTRIBUTES in star_instance.rs.

// How nearly straight up or down a star may be before "level" is taken from the south
// instead of from the vertical, as the cosine of its angle from the vertical.
const NEARLY_OVERHEAD: f32 = 0.999;

struct StarInput {
  // 0 to 3: the dot's corners as a triangle strip.
  @builtin(vertex_index) corner: u32,
  // Unit vector from the eye toward the star.
  @location(0) direction: vec3<f32>,
  // Width of the star, in texels of the browser version's star picture.
  @location(1) size: f32,
  // Its linear colour times how strongly it is painted.
  @location(2) light: vec3<f32>,
}

struct StarOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where in the dot the pixel is: -1 to 1 each way.
  @location(0) within: vec2<f32>,
  @location(1) light: vec3<f32>,
}

@vertex
fn vs_main(in: StarInput) -> StarOutput {
  let within = vec2<f32>(f32(in.corner & 1u), f32(in.corner >> 1u)) * 2.0 - 1.0;
  let guide = select(
    vec3<f32>(0.0, 1.0, 0.0),
    vec3<f32>(0.0, 0.0, 1.0),
    abs(in.direction.y) > NEARLY_OVERHEAD,
  );
  let level = normalize(cross(in.direction, guide));
  let upright = cross(level, in.direction);
  // A picture's texel, stretched by the GPU, fades to nothing one texel either side of its
  // middle: the dot does the same.
  let reach = in.size * STAR_TEXEL_RADIANS;
  let toward = in.direction + (level * within.x + upright * within.y) * reach;

  var out: StarOutput;
  // A direction, not a place: with w of 0 it stays round the eye and lands at the farthest
  // depth, where the sky is.
  out.clip_position = frame.view_projection * vec4<f32>(toward, 0.0);
  out.within = within;
  out.light = in.light;
  return out;
}

@fragment
fn fs_main(in: StarOutput) -> @location(0) vec4<f32> {
  let fade = (1.0 - abs(in.within.x)) * (1.0 - abs(in.within.y));

  return vec4<f32>(in.light * (fade * sky.dome_tint.a), 0.0);
}
