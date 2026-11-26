// A diver's bubbles: small glossy balls, half see-through, lit as the water is. Mirrors the
// material of bubbles.js. scene/frame.wgsl, scene/lit.wgsl and scene/glossy.wgsl are put
// ahead of this by shader_source.rs, and the constants in capitals by water_constants.rs.

struct BubbleInput {
  // A corner of the ball of radius 1, which is also the way its surface faces there.
  @location(0) corner: vec3<f32>,
  // Per bubble: its middle relative to the camera's place on the map, in meters. Locations
  // 1-2 must match BubbleInstance::ATTRIBUTES in bubble_instance.rs.
  @location(1) center: vec3<f32>,
  // Per bubble: its radius, in meters.
  @location(2) radius: f32,
}

struct BubbleOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

@vertex
fn vs_main(in: BubbleInput) -> BubbleOutput {
  var out: BubbleOutput;
  out.position = in.center + in.corner * in.radius;
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.normal = in.corner;
  return out;
}

@fragment
fn fs_main(in: BubbleOutput) -> @location(0) vec4<f32> {
  let normal = normalize(in.normal);
  let edge_roughness = edge_roughness_of(normal);
  let lit = lit_and_hazed(
    BUBBLE_COLOR,
    BUBBLE_ROUGHNESS,
    edge_roughness,
    in.position,
    normal,
    normal,
  );

  return vec4<f32>(lit, BUBBLE_OPACITY);
}
