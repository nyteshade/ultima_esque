// Falling rain, snow or blown dust round the eye: each drop a small card turned to face the
// camera across the level, tilted the way it is falling, with a soft round spot painted on
// it so a flake is never a square and a streak tapers at its ends. Mirrors
// precipitation.js; where each drop is and how large is the rule of `Rainfall` in
// rules::weather. scene/frame.wgsl and weather.wgsl are put ahead of this by
// shader_source.rs, and the constants in capitals by precipitation_renderer.rs.

struct DropInput {
  // Per drop: where it is, relative to the camera's place on the map. Locations 0 and 1
  // must match DropInstance::ATTRIBUTES in drop_instance.rs.
  @location(0) place: vec3<f32>,
  // Per drop: its size as a share of its kind's, 0-1.
  @location(1) size: f32,
}

struct DropOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where the point is on the card: -1 to 1 across it and along it.
  @location(0) on_card: vec2<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

// The four corners of a card, as a triangle strip.
@vertex
fn vs_main(@builtin(vertex_index) corner: u32, in: DropInput) -> DropOutput {
  let on_card = vec2<f32>(f32(corner & 1u), f32((corner >> 1u) & 1u)) * 2.0 - 1.0;
  // The card faces the camera across the level, as the browser version turns it by the
  // camera's yaw, then leans about the line of sight: its top upwind.
  let right = frame.camera_right.xyz;
  let upright = vec3<f32>(0.0, 1.0, 0.0);
  let lean_cos = weather.drop_shape.z;
  let lean_sin = weather.drop_shape.w;
  let across = right * lean_cos + upright * lean_sin;
  let along = upright * lean_cos - right * lean_sin;
  let half = weather.drop_shape.xy * in.size * 0.5;
  var out: DropOutput;
  out.position = in.place + across * (on_card.x * half.x) + along * (on_card.y * half.y);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.on_card = on_card;
  return out;
}

// How solid the spot painted on a card is `out` from its middle, 0 at the middle to 1 at
// the edge of the round spot: straight between the stops of the browser version's radial
// gradient, and clear beyond its edge.
fn spot(out: f32) -> f32 {
  var stops = DROP_SPOT;
  var solid = 0.0;

  for (var stop = 1; stop < DROP_SPOT_COUNT; stop++) {
    if out >= stops[stop - 1].x && out <= stops[stop].x {
      let span = stops[stop].x - stops[stop - 1].x;

      solid = mix(stops[stop - 1].y, stops[stop].y, (out - stops[stop - 1].x) / span);
    }
  }

  return solid;
}

@fragment
fn fs_main(in: DropOutput) -> @location(0) vec4<f32> {
  let opacity = spot(length(in.on_card)) * weather.drop_color.a;
  // The haze lies over the drop's colour as it lies over the ground's: a drop far off in
  // a fog is the fog's colour.
  let color = mix(weather.drop_color.rgb, frame.haze_color.rgb, haze_at(in.position));

  // Weighed by how much it hides: the blend adds it to what the drop leaves.
  return vec4<f32>(color * opacity, opacity);
}
