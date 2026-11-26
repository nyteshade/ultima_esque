// The one triangle that covers the whole picture, which every step after the picture is
// lit draws. Put ahead of each of their shaders by shader_source.rs.

struct WholePicture {
  @builtin(position) clip_position: vec4<f32>,
  // Where the pixel is in the picture: 0 to 1 across and down.
  @location(0) at: vec2<f32>,
}

@vertex
fn vs_whole_picture(@builtin(vertex_index) corner: u32) -> WholePicture {
  // Corners at (0, 0), (2, 0) and (0, 2) of the picture: the picture is the part from 0 to 1.
  let at = vec2<f32>(f32((corner << 1u) & 2u), f32(corner & 2u));
  var out: WholePicture;
  // Clip space runs -1 to 1 with y up; the picture runs 0 to 1 with y down.
  out.clip_position = vec4<f32>(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
  out.at = at;
  return out;
}
