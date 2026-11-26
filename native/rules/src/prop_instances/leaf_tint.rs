//! What colour a tree's crown is. Mirrors `leafTint` and `isEvergreen` in
//! `renderer/prop-instances.js`.

use world::PropRecord;
use world::js_number::element;

use crate::color::{Rgb, scale};

/// Casts of colour an evergreen may have, as multipliers on its red, green and blue. They
/// stay within green: a pine doesn't turn gold. Same table as `NEEDLE_CASTS` in
/// prop-instances.js.
pub const NEEDLE_CASTS: [Rgb; 5] = [
  [1.0, 1.0, 1.0],
  [0.88, 1.02, 1.06],
  [0.84, 0.92, 0.86],
  [0.94, 1.05, 0.9],
  [1.0, 1.0, 1.0],
];

/// Casts of leaf colour a broadleaf tree may have: mostly plain, with some yellower, some
/// bluer, some darker and a few turning gold. Same table as `LEAF_CASTS` in
/// prop-instances.js.
pub const LEAF_CASTS: [Rgb; 10] = [
  [1.0, 1.0, 1.0],
  [1.0, 1.0, 1.0],
  [1.0, 1.0, 1.0],
  [1.18, 1.06, 0.72],
  [0.86, 1.02, 1.08],
  [0.82, 0.9, 0.84],
  [1.1, 1.08, 0.9],
  [0.92, 1.06, 0.88],
  [1.0, 1.0, 1.0],
  [1.45, 1.05, 0.5],
];

/// The cast of a crown whose record names none: plain leaf.
const PLAIN: Rgb = [1.0, 1.0, 1.0];

/// The tree's own number, from how it is turned, that picks its cast of leaf: the turn
/// times this, rounded down. Same value as `CAST_SPREAD` in prop-instances.js.
const CAST_SPREAD: f64 = 9973.0;

/// The parts of a model's name that mark it as keeping its needles. Same names as the
/// pattern in `isEvergreen`.
const EVERGREENS: [&str; 4] = ["conifer", "palm", "cactus", "kelp"];

/// Says whether a model keeps its needles, by its ID in the manifest: true for conifers,
/// palms, cacti and kelp. Its crown then takes a cast from [`NEEDLE_CASTS`], where any
/// other takes one from [`LEAF_CASTS`].
pub fn is_evergreen(id: &str) -> bool {
  EVERGREENS.iter().any(|name| id.contains(name))
}

/// Says what the red, green and blue of a tree's crown are multiplied by. No two trees
/// are the same green: each takes one of a few casts of leaf, set by how the tree itself
/// is turned, so it is the same tree every time it is seen. `evergreen` is what
/// [`is_evergreen`] says of its model.
///
/// A record read from the world file is turned by a share of a whole turn from 0 up to
/// 1, which always names a cast. For any other turn (less than none, or not a number),
/// where the JavaScript fails, the crown is plain leaf.
pub fn leaf_tint(record: &PropRecord, evergreen: bool) -> Rgb {
  let casts: &[Rgb] = if evergreen {
    &NEEDLE_CASTS
  } else {
    &LEAF_CASTS
  };
  #[expect(
    clippy::cast_precision_loss,
    reason = "a table of five or ten casts: its length is a small whole number"
  )]
  let count = casts.len() as f64;
  let cast = element(casts, (record.rotation * CAST_SPREAD).floor() % count).unwrap_or(PLAIN);

  scale(cast, record.tint)
}
