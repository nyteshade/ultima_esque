//! Mixing two paints into the one a coarser part is painted with.

use crate::mesh::Paint;

/// `paint` with `share` (0–1) of its colour replaced by `other`'s: the mean colour of a
/// face of which that share is covered by the other (boards with their battens, stones
/// with their joints), for the level where the two are built as one part.
pub(crate) fn mixed(paint: &Paint, other: &Paint, share: f64) -> Paint {
  let share = share.clamp(0.0, 1.0);
  let mut color = paint.color;

  for (channel, with) in color.iter_mut().zip(other.color) {
    *channel += (with - *channel) * share;
  }

  Paint { color, ..*paint }
}
