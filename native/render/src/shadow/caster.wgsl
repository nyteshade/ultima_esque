// What a shader that draws into a shadow map is told. Put ahead of each such shader by
// shader_source.rs. The fields must match CasterValues in shadow_maps.rs.

struct Caster {
  // Takes a point given relative to the camera's place on the map to the shadow map: x and
  // y run -1 to 1 across and up it, z is 0 at the end nearest the sun and 1 at the far end.
  to_clip: mat4x4<f32>,
  // xy: the camera's place on the map, in meters east and south, as `Frame::place` of
  // scene/frame.wgsl. zw are unused.
  place: vec4<f32>,
  // The wind as leaves feel it: `Frame::wind` of scene/frame.wgsl. What sways in the
  // picture sways the same in its shadow.
  wind: vec4<f32>,
}

@group(0) @binding(0) var<uniform> caster: Caster;
