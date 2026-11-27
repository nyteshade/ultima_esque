// The aurora: curtains of coloured light hung high in the polar sky round the eye, each
// painted with rays that slide slowly along it, brightening and fading as aurora.js has
// them. Their light is added to the picture and hidden by the land in front of them; the
// haze does not touch them. scene/frame.wgsl and weather.wgsl are put ahead of this by
// shader_source.rs, and the constants in capitals by aurora_renderer.rs.

struct AuroraInput {
  // Where the corner is from the eye, in meters. Locations 0-2 must match
  // AuroraVertex::ATTRIBUTES in aurora_vertex.rs.
  @location(0) offset: vec3<f32>,
  // Where it is on the curtain's picture: along it, and down it from the top.
  @location(1) on_picture: vec2<f32>,
  // Which curtain it belongs to.
  @location(2) curtain: u32,
}

struct AuroraOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) on_picture: vec2<f32>,
  // The curtain's colour by how much of its light it adds this frame.
  @location(1) @interpolate(flat) light: vec3<f32>,
}

@vertex
fn vs_main(in: AuroraInput) -> AuroraOutput {
  var colors = AURORA_COLORS;
  let glows = weather.aurora.xyz;
  let curtain = min(in.curtain, u32(AURORA_COLORS_COUNT) - 1u);
  var out: AuroraOutput;
  out.clip_position = frame.view_projection * vec4<f32>(frame.camera_position.xyz + in.offset, 1.0);
  out.on_picture = in.on_picture;
  out.light = colors[curtain] * glows[curtain];
  return out;
}

@fragment
fn fs_main(in: AuroraOutput) -> @location(0) vec4<f32> {
  let rays = textureSample(aurora_rays, aurora_sampler, in.on_picture + vec2<f32>(weather.aurora.w, 0.0)).r;
  // A curtain fades in from each of its ends, so it has no hard edge where it stops. The
  // browser version's curtains end square.
  let along = in.on_picture.x;
  let ends = smoothstep(0.0, CURTAIN_END_FADE, along) * smoothstep(0.0, CURTAIN_END_FADE, 1.0 - along);

  return vec4<f32>(in.light * rays * ends, 0.0);
}
