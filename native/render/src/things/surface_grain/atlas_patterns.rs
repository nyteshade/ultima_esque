//! The six patterns of `PATTERNS` in `renderer/textures/model-atlas.js`, number for number.
//! `u` is across a part and `v` along it, each 0–1 over one repeat; the answer is the gray
//! the model's colour is multiplied by. `fbm(u, v, cycles, octaves, seed)` is the same
//! call as the JavaScript's.

use world::noise::fbm;
use world::rng::hash_ints;

use super::wood_knot::{PLANKS, wood_knot};

/// 2^32: what a hash is divided by to make it a share. Same value as the `4294967296` in
/// model-atlas.js.
const HASH_SPAN: f64 = 4_294_967_296.0;

/// Tree bark: dark furrows running along the part between lighter ridges, with a fine
/// grain. `bark` in model-atlas.js.
pub(super) fn bark(u: f64, v: f64) -> f64 {
  let wobble = 0.05 * fbm(0.3, v, 3.0, 2, 501.0);
  let furrow = 1.0 - (fbm(u + wobble, 0.37, 5.0, 3, 523.0).abs() * 3.2).min(1.0);
  let grain = fbm(u, v, 24.0, 2, 547.0);

  0.4 + 0.5 * furrow + 0.1 * grain
}

/// Leaf: a soft mottling. `leaf` in model-atlas.js.
pub(super) fn leaf(u: f64, v: f64) -> f64 {
  0.82 + 0.2 * fbm(u, v, 14.0, 3, 601.0)
}

/// Stone in one piece: a coarse and a fine speckle. `stone` in model-atlas.js.
pub(super) fn stone(u: f64, v: f64) -> f64 {
  0.87 + 0.1 * fbm(u, v, 12.0, 4, 701.0) + 0.06 * fbm(u, v, 48.0, 2, 709.0)
}

/// Sawn timber: four planks across a repeat with dark seams between, streaked along
/// their length, with a knot here and there inside a plank, the streaks parting round
/// it. `wood` in model-atlas.js.
pub(super) fn wood(u: f64, v: f64) -> f64 {
  let plank = (u * PLANKS).floor();
  let across = u * PLANKS - plank;
  let seam = if across < 0.035 { 0.55 } else { 1.0 };
  let knot = wood_knot(plank, across, v);
  let streak = fbm(
    u + 0.02 * fbm(0.2, v, 2.0, 2, 811.0) + knot.bend,
    0.11,
    30.0,
    2,
    823.0,
  );

  (0.8 + 0.14 * streak + 0.06 * fbm(u, v, 3.0, 2, 839.0)) * seam * knot.gray
}

/// Coursed stonework: eight courses to a repeat along `u`, four blocks to a repeat along
/// `v` with every other course shifted half a block, mortar between, each block its own
/// tone. `masonry` in model-atlas.js, where `u` runs up the wall.
pub(super) fn masonry(u: f64, v: f64) -> f64 {
  let course = (u * 8.0).floor();
  let along = v * 4.0 + if course % 2.0 == 0.0 { 0.0 } else { 0.5 };
  let mortar = if u * 8.0 - course < 0.07 || along % 1.0 < 0.035 {
    0.6
  } else {
    1.0
  };
  let tone = f64::from(hash_ints(&[
    world::js_number::to_int32(course),
    world::js_number::to_int32(along.floor() % 4.0),
    881,
  ]))
    / HASH_SPAN;

  (0.82 + 0.14 * tone + 0.05 * fbm(u, v, 24.0, 2, 907.0)) * mortar
}
