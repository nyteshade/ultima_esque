// What the sky's three shaders share: what they are told each frame, and the way each pixel
// looks. Put ahead of each of them, after scene/frame.wgsl and srgb.wgsl (whose `decoded`
// the night sky and the moon are drawn through), by shader_source.rs. The fields
// and their order must match SkyValues in sky_values.rs. The constants in capitals that are
// not declared here are written ahead of this text by sky_constants.rs.

struct Sky {
  // rgb: what the day sky's own colours are multiplied by: dark at night, warm at dusk.
  // a: how strongly the night sky and its stars show over it, 0-1.
  dome_tint: vec4<f32>,
  // rgb: colour of the haze at the horizon. a: 1 when it is drawn in front of the overcast.
  band: vec4<f32>,
  // rgb: colour of the overcast. a: how much of the sky it hides, 0-1.
  veil: vec4<f32>,
  // xyz: unit vector toward the sun. w: 1 when the sun and its glow are shown.
  sun: vec4<f32>,
  // rgb: colour of the sun's glow times its strength. a is unused.
  glow: vec4<f32>,
  // xyz: unit vector toward the moon. w: 1 when the moon is shown.
  moon: vec4<f32>,
  // x: half the width of the terminator's ellipse, as a share of the disc's radius.
  // y: 1 when the lit limb is on the right, -1 on the left. z: 1 for a crescent, 0 for a
  // gibbous moon. w is unused.
  moon_face: vec4<f32>,
}

@group(1) @binding(0) var<uniform> sky: Sky;

// Corners of the one triangle that covers the whole picture.
const COVERING_CORNERS: u32 = 3u;

struct WholePicture {
  @builtin(position) clip_position: vec4<f32>,
  // Where the pixel is in the picture: -1 to 1 across and up.
  @location(0) across_and_up: vec2<f32>,
}

// One triangle that covers the whole picture, at the farthest depth, so that it shows only
// where nothing nearer was drawn.
@vertex
fn vs_whole_picture(@builtin(vertex_index) corner: u32) -> WholePicture {
  // Corners at (-1, -1), (3, -1) and (-1, 3): the picture is the part from -1 to 1.
  let at = vec2<f32>(f32((corner << 1u) & 2u), f32(corner & 2u)) * 2.0 - 1.0;
  var out: WholePicture;
  out.clip_position = vec4<f32>(at, 0.0, 1.0);
  out.across_and_up = at;
  return out;
}

// Unit vector from the eye through a pixel: x east, y up, z south.
fn view_ray(across_and_up: vec2<f32>) -> vec3<f32> {
  return normalize(
    frame.camera_forward.xyz
      + frame.camera_right.xyz * (across_and_up.x * frame.lens.x)
      + frame.camera_up.xyz * (across_and_up.y * frame.lens.y),
  );
}
