//! The grain of the surfaces the browser version had no pattern for and drew `plain`:
//! plaster, thatch, roof tile, worked metal and cloth. Each is built as the atlas's own
//! patterns are, from the same noise, and stays within the same range of grays (about
//! 0.6 to 1) so that no surface is darker overall than its neighbours for its grain.
//! `across` and `up` are 0–1 over one repeat.

use world::noise::fbm;
use world::rng::hash_ints;

/// 2^32: what a hash is divided by to make it a share.
const HASH_SPAN: f64 = 4_294_967_296.0;

/// Limewash over a hand-trowelled wall: broad faint blotches where the wash took unevenly
/// (five to a repeat, a tenth of the gray) and the fine tooth of the plaster (forty to a
/// repeat, a twentieth), about a mean of 0.92: a wall reads as plastered, never as stone.
pub(super) fn plaster(across: f64, up: f64) -> f64 {
  0.92 + 0.1 * fbm(across, up, 5.0, 3, 1009.0) + 0.05 * fbm(across, up, 40.0, 2, 1013.0)
}

/// Thatch: stalks laid down the roof, so the streaks run along `up` and vary quickly
/// across (sixty stalks' worth to a repeat), darker between bundles (six to a repeat).
/// The stalk streak is the atlas's own wood streak, twice as fine.
pub(super) fn thatch(across: f64, up: f64) -> f64 {
  let stalks = fbm(
    across + 0.02 * fbm(0.3, up, 3.0, 2, 1021.0),
    0.23,
    60.0,
    2,
    1031.0,
  );

  0.8 + 0.16 * stalks + 0.08 * fbm(across, up, 6.0, 2, 1033.0)
}

/// Roof tiles: six courses to a repeat up the roof and five tiles to a repeat across,
/// every other course shifted half a tile as tiles are hung, the shadow of each course's
/// lower edge and of each joint, each tile fired to its own tone (a fifth of the gray,
/// more than a wall's blocks: kiln tiles vary).
pub(super) fn tile(across: f64, up: f64) -> f64 {
  let course = (up * 6.0).floor();
  let along = across * 5.0 + if course % 2.0 == 0.0 { 0.0 } else { 0.5 };
  let edge = if up * 6.0 - course < 0.1 || along % 1.0 < 0.05 {
    0.62
  } else {
    1.0
  };
  let tone = f64::from(hash_ints(&[
    world::js_number::to_int32(course),
    world::js_number::to_int32(along.floor() % 5.0),
    1039,
  ]))
    / HASH_SPAN;

  (0.78 + 0.2 * tone + 0.04 * fbm(across, up, 30.0, 2, 1049.0)) * edge
}

/// Hand-worked iron: the shallow marks of the hammer (ten to a repeat) under a fine
/// pitting (fifty to a repeat), about a mean of 0.9.
pub(super) fn metal(across: f64, up: f64) -> f64 {
  0.9 + 0.08 * fbm(across, up, 10.0, 3, 1051.0) + 0.04 * fbm(across, up, 50.0, 2, 1061.0)
}

/// Woven cloth: a plain weave, thirty-two threads each way to a repeat, each crossing a
/// little lighter where the thread lies on top, and the unevenness of hand-spun yarn.
pub(super) fn cloth(across: f64, up: f64) -> f64 {
  let over = ((across * 32.0).floor() + (up * 32.0).floor()) % 2.0 == 0.0;

  0.88 + if over { 0.07 } else { 0.0 } + 0.06 * fbm(across, up, 8.0, 2, 1063.0)
}
