// The farthest surface over every square of the picture, at each size from half the
// picture's down to one texel: each texel holds the greatest distance ahead of the camera,
// in meters, of any surface in the square it covers. A ball whose nearest point is further
// ahead than that, over all the texels its outline covers, is behind everything there and
// cannot be seen. The constants in capitals are written by hi_z.rs.

@group(0) @binding(0) var finer: texture_2d<f32>;
@group(0) @binding(1) var coarser: texture_storage_2d<r32float, write>;
@group(1) @binding(0) var depth: texture_depth_multisampled_2d;

// The finest size, from the picture's own depth: every sample of the two by two pixels a
// texel covers, the farthest of them. Through a gap between leaves no wider than a sample
// the farthest is what lies beyond, so nothing seen through it is taken for hidden.
// Depth is reversed and endless: 1 at the nearest distance drawn, NEAR_METERS, falling
// to 0 at infinity, where only sky was drawn.
@compute @workgroup_size(HI_Z_GROUP_SIDE, HI_Z_GROUP_SIDE)
fn first(@builtin(global_invocation_id) id: vec3<u32>) {
  let size = textureDimensions(coarser);

  if any(id.xy >= size) {
    return;
  }

  let last = vec2<i32>(textureDimensions(depth)) - 1;
  var farthest = 1.0;

  for (var y = 0; y < 2; y++) {
    for (var x = 0; x < 2; x++) {
      let pixel = min(vec2<i32>(id.xy) * 2 + vec2<i32>(x, y), last);

      for (var sample = 0; sample < i32(DEPTH_SAMPLES); sample++) {
        farthest = min(farthest, textureLoad(depth, pixel, sample));
      }
    }
  }

  let ahead = select(SKY_METERS, NEAR_METERS / farthest, farthest > 0.0);

  textureStore(coarser, vec2<i32>(id.xy), vec4<f32>(ahead));
}

// Each coarser size from the one before: the farthest of the texels a texel covers. Each
// size is half the one before rounded down, so where the size before was odd its last
// column or row would belong to no texel: the last texel takes it in, three texels wide.
@compute @workgroup_size(HI_Z_GROUP_SIDE, HI_Z_GROUP_SIDE)
fn next(@builtin(global_invocation_id) id: vec3<u32>) {
  let size = textureDimensions(coarser);

  if any(id.xy >= size) {
    return;
  }

  let finer_size = textureDimensions(finer);
  let at = vec2<i32>(id.xy) * 2;
  let odd_last = (finer_size % 2u == vec2<u32>(1u)) & (id.xy + 1u == size);
  let reach = vec2<i32>(1) + vec2<i32>(odd_last);
  let last = vec2<i32>(finer_size) - 1;
  var farthest = 0.0;

  for (var y = 0; y <= reach.y; y++) {
    for (var x = 0; x <= reach.x; x++) {
      farthest = max(farthest, textureLoad(finer, min(at + vec2<i32>(x, y), last), 0).r);
    }
  }

  textureStore(coarser, vec2<i32>(id.xy), vec4<f32>(farthest));
}
