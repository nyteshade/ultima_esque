// The jointed figure as the sun sees it: only its depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl and `joints` from joints.wgsl, which
// shader_source.rs puts ahead of this. Locations 0, 3, 5, 6 and 7 must match
// FigureVertex::ATTRIBUTES in figure_vertex.rs.

@vertex
fn vs_main(
  // Meters from the joint the vertex moves with.
  @location(0) position: vec3<f32>,
  // Which joint.
  @location(3) joint: u32,
  // The second joint the vertex follows, and its share of the vertex's place.
  @location(5) joint_b: u32,
  @location(6) share_b: f32,
  // The same place, in meters from the second joint's pivot.
  @location(7) position_b: vec3<f32>,
) -> @builtin(position) vec4<f32> {
  // The same blend the lit shader makes, so the shadow falls where the figure stands.
  let a = joints.to_world[joint] * vec4<f32>(position, 1.0);
  let b = joints.to_world[joint_b] * vec4<f32>(position_b, 1.0);

  return caster.to_clip * mix(a, b, share_b);
}
