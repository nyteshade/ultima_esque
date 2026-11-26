// The ground as the sun sees it: only its depth is drawn, into a shadow map.
// `Caster` and `caster` come from shadow/caster.wgsl, which shader_source.rs puts ahead of
// this. Location 0 must match TerrainVertex::ATTRIBUTES in terrain_vertex.rs; location 4 must
// match OFFSET_ATTRIBUTES in terrain_renderer/pipelines.rs.

@vertex
fn vs_main(
  // Meters from the chunk's north-west corner at sea level.
  @location(0) position: vec3<f32>,
  // Per chunk: where its north-west corner is relative to the camera's place on the map.
  @location(4) chunk_offset: vec3<f32>,
) -> @builtin(position) vec4<f32> {
  return caster.to_clip * vec4<f32>(position + chunk_offset, 1.0);
}
