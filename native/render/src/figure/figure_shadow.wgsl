// The jointed figure as the sun sees it: only its depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl and `joints` from joints.wgsl, which
// shader_source.rs puts ahead of this. Locations 0 and 3 must match FigureVertex::ATTRIBUTES
// in figure_vertex.rs.

@vertex
fn vs_main(
  // Meters from the joint the vertex moves with.
  @location(0) position: vec3<f32>,
  // Which joint.
  @location(3) joint: u32,
) -> @builtin(position) vec4<f32> {
  return caster.to_clip * joints.to_world[joint] * vec4<f32>(position, 1.0);
}
