// The jointed figure: each vertex moves with one joint, and is lit, shadowed and hazed as
// the ground and the water are, each part by its own material's roughness.
// `Frame`, `frame` and the shadow maps come from scene/frame.wgsl, `lit_and_hazed` from
// scene/glossy.wgsl and `joints` from joints.wgsl, which shader_source.rs puts ahead of
// this. Locations 0-4 must match FigureVertex::ATTRIBUTES in figure_vertex.rs.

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
  let joint = joints.to_world[in.joint];
  var out: VertexOutput;
  out.position = (joint * vec4<f32>(in.position, 1.0)).xyz;
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  // A joint only turns and moves, so its matrix turns a normal as it turns a point.
  out.normal = (joint * vec4<f32>(in.normal, 0.0)).xyz;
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
