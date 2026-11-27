// The bolt seen when lightning strikes: two ribbons of light, the trunk and its fork, added
// to the picture for as long as the flash lasts and hidden by the land in front of them.
// Mirrors the material of bolt.js, which the haze does not touch. scene/frame.wgsl and
// weather.wgsl are put ahead of this by shader_source.rs.

struct BoltInput {
  // A corner of a ribbon, relative to the camera's place on the map (bolt_corners.rs).
  @location(0) place: vec3<f32>,
}

@vertex
fn vs_main(in: BoltInput) -> @builtin(position) vec4<f32> {
  return frame.view_projection * vec4<f32>(in.place, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
  return vec4<f32>(weather.bolt.rgb, 0.0);
}
