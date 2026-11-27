// The rainbow: a ring of colour 42 degrees out from the point directly opposite the sun,
// facing the eye, its light added to the picture and hidden by the land in front of it;
// whatever part of the ring stands above the land is the bow. Mirrors rainbow.js, whose
// material the haze does not touch. scene/frame.wgsl and weather.wgsl are put ahead of
// this by shader_source.rs, and the constants in capitals by bow_renderer.rs from
// rules::weather.

struct BowOutput {
  @builtin(position) clip_position: vec4<f32>,
  // The light the bow adds here, before its opacity.
  @location(0) color: vec3<f32>,
}

// The six corners of each quad of the ring: BOW_SEGMENTS round it by BOW_RINGS across it,
// as two triangles each.
@vertex
fn vs_main(@builtin(vertex_index) corner: u32) -> BowOutput {
  var steps = array<vec2<u32>, 6>(
    vec2<u32>(0u, 0u), vec2<u32>(1u, 0u), vec2<u32>(0u, 1u),
    vec2<u32>(1u, 0u), vec2<u32>(1u, 1u), vec2<u32>(0u, 1u),
  );
  let quad = corner / 6u;
  let step = steps[corner % 6u];
  let round_the_ring = quad % BOW_SEGMENTS + step.x;
  let ring = quad / BOW_SEGMENTS + step.y;
  let across = f32(ring) / f32(BOW_RINGS);
  let turn = f32(round_the_ring) / f32(BOW_SEGMENTS) * 2.0 * PI;
  let radius = mix(BOW_EDGES.x, BOW_EDGES.y, across);
  // The ring faces the eye from opposite the sun.
  let toward = weather.bow.xyz;
  let side = normalize(cross(toward, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(toward.y) > BOW_NEARLY_UPRIGHT)));
  let upward = cross(side, toward);
  let middle = frame.camera_position.xyz + toward * BOW_REACH;
  let position = middle + (side * cos(turn) + upward * sin(turn)) * radius;
  var colors = BOW_RING_COLORS;
  var out: BowOutput;
  out.clip_position = frame.view_projection * vec4<f32>(position, 1.0);
  out.color = colors[ring];
  return out;
}

@fragment
fn fs_main(in: BowOutput) -> @location(0) vec4<f32> {
  return vec4<f32>(in.color * weather.bow.w, 0.0);
}
