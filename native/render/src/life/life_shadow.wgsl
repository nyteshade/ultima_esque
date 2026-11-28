// Living things as the sun sees them: only their depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl and the bones and instances from
// life_shared.wgsl, which shader_source.rs puts ahead of this. Locations 0, 4 and 5 must
// match LifeGpuVertex::ATTRIBUTES in life_gpu_vertex.rs.

@vertex
fn vs_main(
  // Metres in the thing's own space as it stands at rest.
  @location(0) position: vec3<f32>,
  // The bone, the dye, the piece and the glow, a byte each.
  @location(4) tags: u32,
  // The second bone and its share of the corner's place, a byte each.
  @location(5) blend: u32,
  @builtin(instance_index) instance: u32,
) -> @builtin(position) vec4<f32> {
  if !has_piece(instance, tag(tags, 2u)) {
    return NOWHERE;
  }

  let first = instances[instance].first_bone;
  let bone = bones[first + tag(tags, 0u)];
  let other = bones[first + tag(blend, 0u)];
  let weight = f32(tag(blend, 1u)) / WEIGHT_ONE;
  // As life.wgsl places it: between where each of the corner's two bones would put it.
  let placed = mix(
    bone * vec4<f32>(position, 1.0),
    other * vec4<f32>(position, 1.0),
    weight,
  );

  return caster.to_clip * placed;
}
