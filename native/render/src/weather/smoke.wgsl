// Chimney smoke: puffs that rise from each chimney, lean over downwind, swell and thin
// away. Each puff is a card turned to face the eye and shaded as the round puff it stands
// for: thickest through its middle and thinning to nothing at its rim, lit by the one
// lighting function as the browser version's matt spheres are, so the sun, the sky, the
// shadows, the clouds' shadows and the haze fall on it as on everything else. Mirrors
// interiors/smoke.js; where each puff is and how big is the rule of `puff_at` in
// rules::interiors::smoke_puffs. scene/frame.wgsl, scene/lit.wgsl, scene/glossy.wgsl and
// weather.wgsl are put ahead of this by shader_source.rs, with the constants of the
// shadow maps and of the lighting.

struct PuffInput {
  // Per puff: its middle, relative to the camera's place on the map. Locations 0 and 1
  // must match PuffInstance::ATTRIBUTES in puff_instance.rs.
  @location(0) place: vec3<f32>,
  // Per puff: how far across it is, in meters.
  @location(1) size: f32,
}

struct PuffOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where the point is on the card: -1 to 1 across it and up it.
  @location(0) on_card: vec2<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

// The four corners of a card, as a triangle strip.
@vertex
fn vs_main(@builtin(vertex_index) corner: u32, in: PuffInput) -> PuffOutput {
  let on_card = vec2<f32>(f32(corner & 1u), f32((corner >> 1u) & 1u)) * 2.0 - 1.0;
  let radius = in.size * 0.5;
  var out: PuffOutput;
  out.position = in.place
    + (frame.camera_right.xyz * on_card.x + frame.camera_up.xyz * on_card.y) * radius;
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.on_card = on_card;
  return out;
}

@fragment
fn fs_main(in: PuffOutput) -> @location(0) vec4<f32> {
  let out = dot(in.on_card, in.on_card);

  if out >= 1.0 {
    discard;
  }

  // How far through the round puff the line of sight runs here, as a share of its
  // breadth: the round puff's own depth, which is also how much of the eye's way it faces.
  let through = sqrt(1.0 - out);
  let toward_eye = -frame.camera_forward.xyz;
  let normal = normalize(
    frame.camera_right.xyz * in.on_card.x + frame.camera_up.xyz * in.on_card.y + toward_eye * through,
  );
  let lit = lit_and_hazed(weather.smoke.rgb, 1.0, 0.0, in.position, normal, normal);
  let opacity = weather.smoke.a * through;

  // Weighed by how much it hides: the blend adds it to what the puff leaves.
  return vec4<f32>(lit * opacity, opacity);
}
