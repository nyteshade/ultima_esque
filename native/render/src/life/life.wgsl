// Living things: each corner moves with its bone, takes its colour from its own shading
// times the drawn thing's dye, and is lit, shadowed and hazed as the ground is; what
// glows adds its own light. `Frame` and `frame` come from scene/frame.wgsl,
// `lit_and_hazed` from scene/glossy.wgsl and the bones and instances from
// life_shared.wgsl, which shader_source.rs puts ahead of this. Locations 0-4 must match
// LifeGpuVertex::ATTRIBUTES in life_gpu_vertex.rs.

struct VertexInput {
  // Metres from the bone's pivot.
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  // Linear colour, or a dyed corner's shading.
  @location(2) color: vec3<f32>,
  // How rough the surface is to light, 0-1.
  @location(3) roughness: f32,
  // The bone, the dye, the piece and the glow, a byte each.
  @location(4) tags: u32,
}

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(2) position: vec3<f32>,
  @location(3) roughness: f32,
  // The light it gives off itself.
  @location(4) emission: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput, @builtin(instance_index) instance: u32) -> VertexOutput {
  var out: VertexOutput;

  if !has_piece(instance, tag(in.tags, 2u)) {
    out.clip_position = NOWHERE;
    return out;
  }

  let bone = bones[instances[instance].first_bone + tag(in.tags, 0u)];
  let dye = tag(in.tags, 1u);
  var color = in.color;

  if dye != 0u {
    color = color * instances[instance].dyes[dye - 1u].rgb;
  }

  out.position = (bone * vec4<f32>(in.position, 1.0)).xyz;
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  // A bone turns, moves and is stretched alike along its axes nearly enough that its
  // matrix turns a normal as it turns a point.
  out.normal = (bone * vec4<f32>(in.normal, 0.0)).xyz;
  out.color = color;
  out.roughness = in.roughness;
  out.emission = select(
    vec3<f32>(0.0),
    color * instances[instance].dyes[ACCENT_SLOT].a,
    tag(in.tags, 3u) != 0u,
  );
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

  return vec4<f32>(lit + in.emission * (1.0 - haze_at(in.position)), 1.0);
}
