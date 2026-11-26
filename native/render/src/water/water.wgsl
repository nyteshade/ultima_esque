// The surface of the sea and the rivers: a level grid lifted by the swell and the tide,
// clear looked down into and the colour of the sky at a glance, catching the sun on its
// small waves, and carrying ice toward the poles. Mirrors the material of water.js.
// scene/frame.wgsl, scene/lit.wgsl, scene/glossy.wgsl and sea.wgsl are put ahead of this by
// shader_source.rs, and the constants in capitals by sea_constants.rs and
// water_constants.rs, each from its constant in `rules`.

struct VertexInput {
  // Meters east and south of the grid's middle. Must match the vertex layout in
  // water_renderer/pipelines.rs.
  @location(0) corner: vec2<f32>,
}

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(0) position: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  let level = in.corner + sea.waves.zw;
  let place = frame.place.xy + level;
  // The tide lifts the whole surface and the swell rides on it; ice lies still. Each
  // corner is lifted by the rise at its own place, and between corners the surface is where
  // the mesh joins them, which `sea_surface_at` answers for whatever floats in it.
  let rise = sea_rise_at(place);
  var out: VertexOutput;
  out.position = vec3<f32>(level.x, SEA_LEVEL_METERS + rise, level.y);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  return out;
}

@fragment
fn fs_main(in: VertexOutput, @builtin(front_facing) from_above: bool) -> @location(0) vec4<f32> {
  let place = frame.place.xy + in.position.xz;
  let to_eye = normalize(frame.camera_position.xyz - in.position);
  // The surface's own shape is taken as level, whatever the swell: three.js does not tilt
  // a normal for a vertex it has moved. Seen from below it faces down.
  let outward = vec3<f32>(0.0, select(-1.0, 1.0, from_above), 0.0);
  // The small waves' tilt, read where three.js reads it: east across the pattern and north
  // up it. Its first part leans the surface east, its second north, its third outward.
  let wave_at = vec2<f32>(place.x / WAVE_TILE.x, -place.y / WAVE_TILE.y) + sea.waves.xy;
  let tilt = textureSample(wave_normals, sea_sampler, as_painted(wave_at)).rgb * 2.0 - 1.0;
  let normal = normalize(vec3<f32>(tilt.x * sea.state.z, outward.y * tilt.z, -tilt.y * sea.state.z));
  // 0 looked at squarely, 1 at a glance, sharpening toward the horizon.
  let glancing = pow(1.0 - abs(dot(normal, to_eye)), GLANCE_POWER);

  // Toward the poles the sea carries ice: where the map of broken patches stands above a
  // level that falls as the latitude rises. `sea_ice_at` of rules::sea_ice answers the
  // same for whoever stands on it, from the same map.
  let icy = ice_cover(place.y);
  let footprint = footprint_of(place);
  var floes = 0.0;

  // Away from the poles there is no ice, and the map is not read.
  if icy > 0.0 {
    // A texel holds the pattern at its corner and is read at its middle, so the lookup is
    // moved half a texel to read what the rule works out for the same place.
    let to_corner = vec2<f32>(FLOE_HALF_TEXEL, -FLOE_HALF_TEXEL);
    var patches = 0.0;

    for (var layer = 0; layer < FLOE_SPANS_COUNT; layer++) {
      patches += FLOE_WEIGHTS[layer]
        * painted_at(floe_map, place, footprint, FLOE_SPANS[layer], to_corner).r;
    }

    let edge = mix(FLOE_EDGES.x, FLOE_EDGES.y, icy);

    floes = smoothstep(edge, edge + FLOE_EDGE_WIDTH, patches) * smoothstep(0.0, FLOE_FADE_IN, icy);
  }

  let open_water = mix(WATER_COLOR, sea.sky.rgb, glancing * SKY_SHARE);
  let color = mix(open_water, ICE_COLOR, floes);
  let opacity = mix(
    mix(WATER_OPACITY - CLEARER_STRAIGHT_DOWN, OPACITY_AT_A_GLANCE, glancing),
    1.0,
    floes,
  );
  let roughness = mix(sea.state.w, ICE_ROUGHNESS, floes);
  // A level surface turns nowhere, so nothing is added to its roughness.
  let lit = lit_and_hazed(color, roughness, 0.0, in.position, normal, outward);

  return vec4<f32>(lit, opacity);
}
