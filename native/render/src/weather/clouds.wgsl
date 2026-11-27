// The cloud layer: a wide disc high overhead that follows the camera, showing the cloud map
// pinned to the world and carried downwind, thinning to nothing at the disc's rim so it has
// no edge. Seen from below the thick middle of a cloud is gray and its thin rim bright; seen
// from above the tops take the sun. Mirrors the material of clouds.js, in the arithmetic of
// `cloud_opacity` and `cloud_underside` in rules::weather. scene/frame.wgsl and
// weather.wgsl are put ahead of this by shader_source.rs, and the constants in capitals by
// cloud_renderer.rs.

struct CloudOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(0) position: vec3<f32>,
  // How solid the disc is here, 0 clear to 1 solid: solid at its middle and clear at its
  // rim, and straight between across each triangle of the fan, as the browser version's
  // corner colours are.
  @location(1) solid: f32,
}

// The disc as a fan of CLOUD_SEGMENTS triangles from its middle to its rim, three corners
// each: the middle, then two corners of the rim.
@vertex
fn vs_main(@builtin(vertex_index) corner: u32) -> CloudOutput {
  let segment = corner / 3u;
  let which = corner % 3u;
  var level = vec2<f32>(0.0);
  // How far out the corner is, as a share of the radius: 0 at the middle, 1 on the rim.
  var rim = 0.0;

  if which != 0u {
    let turn = f32(segment + which - 1u) / f32(CLOUD_SEGMENTS) * 2.0 * PI;

    level = vec2<f32>(cos(turn), sin(turn)) * CLOUD_RADIUS;
    rim = 1.0;
  }

  var out: CloudOutput;
  out.position = vec3<f32>(level.x, frame.cloud_shade.w, level.y);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.solid = select(1.0, 0.0, rim > CLOUD_CLEAR_FROM);
  return out;
}

@fragment
fn fs_main(in: CloudOutput) -> @location(0) vec4<f32> {
  let cloud = textureSample(cloud_map, cloud_sampler, cloud_map_at(in.position.xz));
  let edge = frame.cloud_shade.x;
  let opacity = smoothstep(edge, edge + CLOUD_SOFT_EDGE, cloud.a) * in.solid;
  // How deep into a cloud's body the point is, for the darker underside.
  let depth = smoothstep(edge + CLOUD_UNDERSIDE_FROM, edge + CLOUD_UNDERSIDE_FULL, cloud.a);
  let below = cloud.rgb * weather.cloud_below.rgb * (1.0 - depth * CLOUD_UNDERSIDE_DARK);
  let above = cloud.rgb * weather.cloud_above.rgb;
  let color = select(below, above, frame.camera_position.y > frame.cloud_shade.w);
  // The haze lies between the eye and the layer, at the least for the height between them:
  // in a fog that hides everything past a stone's throw no cloud is seen overhead, while
  // under a clear sky, whose haze begins further off than the layer is high, every cloud
  // is. The browser version draws its clouds through any fog (`fog: false`); this is the
  // first step past it.
  let seen = 1.0 - smoothstep(
    frame.haze_range.x,
    frame.haze_range.y,
    abs(frame.cloud_shade.w - frame.camera_position.y),
  );
  let shown = opacity * seen;

  // Weighed by how much it hides: the blend adds it to what the cloud leaves of the sky.
  return vec4<f32>(color * shown, shown);
}
