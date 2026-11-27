// Living things as the sun sees them: only their depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl and the bones and instances from
// life_shared.wgsl, which shader_source.rs puts ahead of this. Locations 0 and 4 must
// match LifeGpuVertex::ATTRIBUTES in life_gpu_vertex.rs.

@vertex
fn vs_main(
  // Metres from the bone's pivot.
  @location(0) position: vec3<f32>,
  // The bone, the dye, the piece and the glow, a byte each.
  @location(4) tags: u32,
  @builtin(instance_index) instance: u32,
) -> @builtin(position) vec4<f32> {
  if !has_piece(instance, tag(tags, 2u)) {
    return NOWHERE;
  }

  let bone = bones[instances[instance].first_bone + tag(tags, 0u)];

  return caster.to_clip * bone * vec4<f32>(position, 1.0);
}
