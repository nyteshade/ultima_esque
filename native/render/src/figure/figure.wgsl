// The jointed figure: each vertex moves with one joint, and is lit, shadowed and hazed as
// the ground and the water are, each part by its own material's roughness.
// `Frame`, `frame` and the shadow maps come from scene/frame.wgsl, `lit_and_hazed` from
// scene/glossy.wgsl and `joints` from joints.wgsl, which shader_source.rs puts ahead of
// this. Locations 0-7 must match FigureVertex::ATTRIBUTES in figure_vertex.rs.

struct VertexInput {
  // Meters from the joint the vertex moves with.
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  // Linear colour of the part.
  @location(2) color: vec3<f32>,
  // Which joint.
  @location(3) joint: u32,
  // How rough the part is to light, 0-1.
  @location(4) roughness: f32,
  // The second joint the vertex follows, and its share of the vertex's place.
  @location(5) joint_b: u32,
  @location(6) share_b: f32,
  // The same place, in meters from the second joint's pivot.
  @location(7) position_b: vec3<f32>,
}

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(2) position: vec3<f32>,
  @location(4) roughness: f32,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  // A corner near a joint follows the joint above it and the one below at once, so the
  // surface bends over the joint instead of creasing at it. A joint's matrix takes a point
  // given from its own pivot, so each half is given its own place: `position` from the
  // first joint's pivot and `position_b` from the second's.
  let a = joints.to_world[in.joint];
  let b = joints.to_world[in.joint_b];
  let share = in.share_b;
  var out: VertexOutput;
  out.position = mix((a * vec4<f32>(in.position, 1.0)).xyz, (b * vec4<f32>(in.position_b, 1.0)).xyz, share);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  // A joint only turns and moves, so its matrix turns a normal as it turns a point.
  out.normal = normalize(mix((a * vec4<f32>(in.normal, 0.0)).xyz, (b * vec4<f32>(in.normal, 0.0)).xyz, share));
  out.color = in.color;
  out.roughness = in.roughness;
  return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
  let normal = normalize(in.normal);
  let lit = lit_and_hazed(
    in.color,
    in.roughness,
    edge_roughness_of(normal),
    in.position,
    normal,
    normal,
  );

  return vec4<f32>(lit, 1.0);
}
