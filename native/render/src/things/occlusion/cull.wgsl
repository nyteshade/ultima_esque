// Leaving out of the picture the copies the last frame's surfaces hid. Each copy chosen
// for the picture (`Record`, cull_record.rs) is looked for in the farthest-surface picture
// of the last frame (hi_z.wgsl), from the view that frame was drawn from (`Previous`,
// seen_from.rs): if the nearest point of the ball that holds it is further ahead than the
// farthest surface anywhere its outline covers, every part of it lay behind what was
// drawn, and it is left out. A copy that is kept is written into its draw's run of the
// kept copies, and its draw's count of copies goes up by one. The constants in capitals
// are written by occlusion_cull.rs.

struct Previous {
  right: vec4<f32>,
  up: vec4<f32>,
  forward: vec4<f32>,
  position: vec4<f32>,
  lens: vec4<f32>,
  shift_size: vec4<f32>,
  counts: vec4<u32>,
}

struct Record {
  ball: vec4<f32>,
  first: u32,
  draw: u32,
  source: u32,
  unused: u32,
}

// One copy as the instance buffer holds it (ThingInstance): four rows.
struct Copy {
  rows: array<vec4<f32>, 4>,
}

@group(0) @binding(0) var<uniform> previous: Previous;
@group(0) @binding(1) var<storage, read> records: array<Record>;
@group(0) @binding(2) var<storage, read> chosen: array<Copy>;
@group(0) @binding(3) var<storage, read_write> kept: array<Copy>;
// Each culled draw's two sets of draw arguments, the closed part's and the thin part's,
// INDIRECT_WORDS words each, as wgpu's indexed indirect draws read them.
@group(0) @binding(4) var<storage, read_write> draws: array<atomic<u32>>;
@group(0) @binding(5) var farthest: texture_2d<f32>;

// Whether a ball whose middle is `middle`, relative to this frame's place on the map, and
// whose radius is `radius` lay wholly behind the last frame's surfaces.
fn hidden(middle: vec3<f32>, radius: f32) -> bool {
  if previous.lens.w < 0.5 {
    return false;
  }

  // Where the ball was relative to the last frame's camera.
  let from_eye = middle + vec3<f32>(previous.shift_size.x, 0.0, previous.shift_size.y) - previous.position.xyz;
  let ahead = dot(from_eye, previous.forward.xyz);
  let nearest = ahead - radius;

  // A ball that reaches to the eye, or behind it, is never left out.
  if nearest <= previous.lens.z {
    return false;
  }

  // Its outline on the last frame's picture, from -1 to 1 across and up, made as large as
  // the ball is at its nearest point: larger than the true outline, never smaller.
  let middle_seen = vec2<f32>(
    dot(from_eye, previous.right.xyz) / (ahead * previous.lens.x),
    dot(from_eye, previous.up.xyz) / (ahead * previous.lens.y),
  );
  let half = radius / (nearest * previous.lens.xy);
  let low = middle_seen - half;
  let high = middle_seen + half;

  // What was partly out of the last frame's picture may be seen in this one.
  if any(low < vec2<f32>(-1.0)) || any(high > vec2<f32>(1.0)) {
    return false;
  }

  // The outline in texels of the finest size, with the picture's rows counted down.
  let size = previous.shift_size.zw;
  let first_texel = vec2<f32>(low.x + 1.0, 1.0 - high.y) * 0.5 * size;
  let last_texel = vec2<f32>(high.x + 1.0, 1.0 - low.y) * 0.5 * size;
  let extent = max(last_texel.x - first_texel.x, last_texel.y - first_texel.y);
  // The size at which the outline is at most one texel across, so at most two by two
  // texels hold it.
  let level = min(ceil(log2(max(extent, 1.0))), f32(previous.counts.x - 1u));
  let texel = exp2(level);
  let edge = vec2<i32>(textureDimensions(farthest, i32(level))) - 1;
  let from_texel = min(vec2<i32>(floor(first_texel / texel)), edge);
  let to_texel = min(vec2<i32>(floor(last_texel / texel)), edge);
  let behind = max(
    max(textureLoad(farthest, from_texel, i32(level)).r, textureLoad(farthest, vec2<i32>(to_texel.x, from_texel.y), i32(level)).r),
    max(textureLoad(farthest, vec2<i32>(from_texel.x, to_texel.y), i32(level)).r, textureLoad(farthest, to_texel, i32(level)).r),
  );

  return nearest > behind;
}

@compute @workgroup_size(CULL_GROUP_SIZE)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  if id.x >= previous.counts.y {
    return;
  }

  let record = records[id.x];

  if hidden(record.ball.xyz, record.ball.w) {
    return;
  }

  let slot = atomicAdd(&draws[record.draw * 2u * INDIRECT_WORDS + INSTANCE_COUNT_WORD], 1u);

  atomicAdd(&draws[(record.draw * 2u + 1u) * INDIRECT_WORDS + INSTANCE_COUNT_WORD], 1u);
  kept[record.first + slot] = chosen[record.source];
}
