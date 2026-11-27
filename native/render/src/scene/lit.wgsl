// How much of the sun reaches a point of a surface out of doors: the shadow maps as every
// lit surface reads them. Put after frame.wgsl and ahead of glossy.wgsl, which lights the
// surface, by shader_source.rs.
// SHADOW_MAPS, SHADOW_MAP_TEXELS, SHADOW_TAP_TEXELS, SHADOW_EDGE_SHARE and
// SHADOW_NORMAL_OFFSET_TEXELS are written ahead of this text from ShadowMaps::wgsl_constants.

// How much of the sun reaches the place `at` (x and y across and down the map, z its depth)
// through one shadow map: 0 in shadow, 1 in the open. Four lookups half a texel out on each
// diagonal, each blended by the GPU over the four texels round it.
fn sun_through_map(map: i32, at: vec3<f32>) -> f32 {
  let reach = SHADOW_TAP_TEXELS / SHADOW_MAP_TEXELS;
  var through = 0.0;

  for (var down = -1; down <= 1; down += 2) {
    for (var across = -1; across <= 1; across += 2) {
      through += textureSampleCompareLevel(
        shadow_maps,
        shadow_sampler,
        at.xy + vec2<f32>(f32(across), f32(down)) * reach,
        map,
        at.z,
      );
    }
  }

  // Four lookups: two each way.
  return through * 0.25;
}

// How much of the sun reaches a point of a surface: 0 in shadow, 1 in the open. `position`
// is relative to the camera's place on the map and `normal` is the surface's unit normal.
//
// The smallest map that holds the point answers. Toward a map's edge it hands over to the
// next one out, and the largest hands over to no shadow at all, so there is no line where
// the shadows change sharpness or stop.
fn sun_reaching(position: vec3<f32>, normal: vec3<f32>) -> f32 {
  var through = 0.0;
  var unanswered = 1.0;

  for (var map = 0; map < i32(SHADOW_MAPS); map++) {
    // Looked up a few texels off the surface, so the surface is not found to shadow itself.
    let lifted = position + normal * (shadows.texel_meters[map] * SHADOW_NORMAL_OFFSET_TEXELS);
    let at = (shadows.to_map[map] * vec4<f32>(lifted, 1.0)).xyz;
    // 0 at the map's edge and outside it, 1 at its middle.
    let inside = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y)) * 2.0;

    if inside > 0.0 && at.z > 0.0 && at.z < 1.0 {
      let share = unanswered * saturate(inside / SHADOW_EDGE_SHARE);

      through += share * sun_through_map(map, at);
      unanswered -= share;
    }

    if unanswered <= 0.0 {
      break;
    }
  }

  // What no map holds is in the open.
  return through + unanswered;
}

// How much of the daylight reaches a point under the clouds, 0-1: a multiplier for the light
// it sends back. `cloudShade` of the browser version's cloud-shade.js, in the arithmetic of
// `cloud_shadow_light` in rules::weather: the cloud map looked up where the line toward
// the sun meets the cloud layer, so each cloud's shadow lies along the sunlight from it and
// crosses the land as the cloud drifts. A point at or above the layer has no cloud over it.
// `position` is relative to the camera's place on the map.
//
// Read at a level of the map's smaller copies chosen by how much ground a pixel covers
// there, not by the GPU from neighbouring pixels: this is called below the haze's early
// return, where neighbouring pixels need not be shaded together.
fn cloud_light(position: vec3<f32>) -> f32 {
  let above = frame.cloud_shade.w - position.y;

  if above <= 0.0 || frame.cloud_shade.z <= 0.0 {
    return 1.0;
  }

  let under = position.xz + frame.cloud_reach.xy * above;
  // How many meters one pixel spans this far from the eye, and how many texels that is.
  let pixel_meters = distance(position, frame.camera_position.xyz) * 2.0 * frame.lens.y
    / frame.viewport.y;
  let texels = pixel_meters * abs(frame.cloud_place.z) * f32(textureDimensions(cloud_map).x);
  let thick = textureSampleLevel(cloud_map, cloud_sampler, cloud_map_at(under), log2(max(texels, 1.0))).a;

  return 1.0 - smoothstep(frame.cloud_shade.x, frame.cloud_shade.y, thick) * frame.cloud_shade.z;
}
