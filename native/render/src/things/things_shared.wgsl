// What the two shaders of things on the land share: how a copy of a model is placed and
// how the wind moves it. Put ahead of things.wgsl and things_shadow.wgsl by
// shader_source.rs; the constants in capitals are written from things_constants.rs.
// Locations 0-3 must match ThingVertex::ATTRIBUTES and 5-8 ThingInstance::ATTRIBUTES.

struct VertexInput {
  // Meters from the model's origin.
  @location(0) position: vec3<f32>,
  // xyz: the normal, as long as the bytes it was packed in leave it. w: how far the wind
  // moves the corner, 0-1.
  @location(1) normal_wind: vec4<f32>,
  // rgb: the square root of each channel's share of BRIGHTEST_COLOR. a is unused.
  @location(2) packed_color: vec4<f32>,
  // x: what the corner is made of (models::Surface::id). yzw: the way the part runs there,
  // each part a signed byte stored as its bits (ThingVertex::surface_along).
  @location(3) surface_along: vec4<u32>,
  // xyz: the model's origin relative to the camera's place on the map. w: its scale.
  @location(5) place_scale: vec4<f32>,
  // xyz: the turn's quaternion, whose w is not negative. w: how much shows (ThingInstance::fade).
  @location(6) turn_fade: vec4<f32>,
  // rgb: tint of everything but leaves. a: where it is in the wind's sway, in radians.
  @location(7) tint_phase: vec4<f32>,
  // rgb: tint of its leaves. a: how wide the whole thing is, in meters.
  @location(8) leaf_size: vec4<f32>,
}

// `vector` turned by the instance's quaternion.
fn turned(turn: vec3<f32>, vector: vec3<f32>) -> vec3<f32> {
  let w = sqrt(max(1.0 - dot(turn, turn), 0.0));

  return vector + 2.0 * cross(turn, cross(turn, vector) + w * vector);
}

// How far the wind moves a corner, in meters east, up and south. `local` is where the
// corner is from the model's origin once turned and scaled, `origin` the model's origin on
// the map (meters east, up, south), `weight` how freely the corner moves and `phase` the
// copy's own place in the sway. A whole crown heaves slowly, more the higher it is, and
// each cluster flutters: `positionNode` of `foliageMaterial` in renderer/models/foliage.js,
// along the one direction the grass leans (rules::grass).
fn wind_sway(local: vec3<f32>, origin: vec3<f32>, weight: f32, phase: f32, wind: vec4<f32>) -> vec3<f32> {
  let at = origin + local;
  let heave = sin(wind.x + origin.x * HEAVE_WAVE.x + origin.z * HEAVE_WAVE.y + phase);
  let flutter = sin(wind.y + at.x * FLUTTER_WAVE.x + at.z * FLUTTER_WAVE.z + at.y * FLUTTER_WAVE.y + phase);
  let reach = max(local.y, 0.0) * HEAVE_PER_METER * (wind.z * HEAVE_PER_WIND + HEAVE_IN_STILL_AIR);
  let quiver = flutter * (wind.z + FLUTTER_IN_STILL_AIR);
  let along = heave * reach + quiver * FLUTTER_REACH.x;

  return vec3<f32>(WIND_HEADING.x * along, quiver * FLUTTER_REACH.y, WIND_HEADING.y * along) * weight;
}

// Where a corner of a copy is, relative to the camera's place on the map, with the wind in
// it. `place` is the camera's place on the map (frame.place.xy for the picture).
fn corner_place(in: VertexInput, place: vec2<f32>, wind: vec4<f32>) -> vec3<f32> {
  let local = turned(in.turn_fade.xyz, in.position) * in.place_scale.w;
  var moved = in.place_scale.xyz + local;

  // Most corners are rooted (trunks, rocks, walls): the wind's waves are worked out only
  // for those it moves.
  if in.normal_wind.w > 0.0 {
    let origin = vec3<f32>(place.x + in.place_scale.x, in.place_scale.y, place.y + in.place_scale.z);

    moved += wind_sway(local, origin, in.normal_wind.w, in.tint_phase.w, wind);
  }

  return moved;
}

// The way the part runs at a corner, in the model's own frame, as ThingVertex packed it:
// each part from -1 to 1, all zero where the part has no direction.
fn corner_along(in: VertexInput) -> vec3<f32> {
  let bytes = in.surface_along.yzw;
  let signed = vec3<f32>(bytes) - select(vec3<f32>(0.0), vec3<f32>(BYTE_VALUES), bytes > vec3<u32>(u32(SIGNED_BYTE_WHOLE)));

  return signed / SIGNED_BYTE_WHOLE;
}

// The corner's own colour, linear, as ThingVertex packed it.
fn corner_color(in: VertexInput) -> vec3<f32> {
  return in.packed_color.rgb * in.packed_color.rgb * BRIGHTEST_COLOR;
}
