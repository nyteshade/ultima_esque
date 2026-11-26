// Things on the land as the sun sees them: only their depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl and the placing and the wind from
// things_shared.wgsl, which shader_source.rs puts ahead of this. The camera's place and
// the wind's place in its waves come with the caster, since a shadow pass does not have
// the frame's group.

@vertex
fn vs_main(in: VertexInput) -> @builtin(position) vec4<f32> {
  return caster.to_clip * vec4<f32>(corner_place(in, caster.place.xy, caster.wind), 1.0);
}
