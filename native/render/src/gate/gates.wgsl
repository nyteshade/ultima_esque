// The gates at the waystones: upright ovals of light added to the picture, hidden by what
// stands nearer and fading with distance. Mirrors the material of waystone-gate-lights.js.
// scene/frame.wgsl is put ahead of this by shader_source.rs, and the constants in capitals
// by gate_renderer.rs from rules::waystone_gates.

struct GateInput {
  // A corner of the disc one meter across: across and up from its middle.
  @location(0) corner: vec2<f32>,
  // Per oval: its middle relative to the camera's place on the map, in meters. Locations
  // 1-3 must match GateInstance::ATTRIBUTES in gate_instance.rs.
  @location(1) center: vec3<f32>,
  // Per oval: unit vector along its width over the ground, as east and south.
  @location(2) across: vec2<f32>,
  // Per oval: what it adds to the picture, as linear red, green and blue.
  @location(3) color: vec3<f32>,
}

struct GateOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

@vertex
fn vs_main(in: GateInput) -> GateOutput {
  let wide = in.corner.x * GATE_WIDTH;
  let position = in.center
    + vec3<f32>(in.across.x * wide, in.corner.y * GATE_HEIGHT, in.across.y * wide);
  var out: GateOutput;
  out.clip_position = frame.view_projection * vec4<f32>(position, 1.0);
  out.color = in.color;
  out.position = position;
  return out;
}

@fragment
fn fs_main(in: GateOutput) -> @location(0) vec4<f32> {
  // A gate is light added to what is there, so what the haze hides of it is simply not
  // added: it fades to nothing with distance, never to the haze's colour.
  let haze = haze_at(in.position);

  return vec4<f32>(in.color * (1.0 - haze), 1.0);
}
