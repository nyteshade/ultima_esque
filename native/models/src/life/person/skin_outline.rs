//! Where the body's own skin is, as a garment over it is built to it: the rings the skin is
//! lofted through, and how far it reaches at any height between them. A collar round the
//! neck is built from these, so that it sits on the skin it is worn over instead of on a
//! guess at how wide a neck is.

use crate::detail::Detail;

use super::body::{FEWEST_TRUNK_RINGS, NECK_RINGS, TRUNK, TRUNK_RINGS};
use super::loft::stations;

/// The rings the body's own skin is lofted through at `detail`, as (height, half-width,
/// half-depth) in metres: the trunk's stations and then the neck's, which is exactly what
/// the body is built from. A garment round the neck is built to these, so that it sits on
/// the skin it is worn over.
#[must_use]
pub(super) fn body_rings(detail: &Detail) -> Vec<(f64, f64, f64)> {
  let mut rings = stations(&TRUNK, detail.bands(TRUNK_RINGS).max(FEWEST_TRUNK_RINGS));

  rings.extend_from_slice(&NECK_RINGS);

  rings
}

/// The half-width and half-depth of the body's own skin at `y` metres up, in metres, from
/// the rings [`body_rings`] gives: the straight band between the two rings either side of
/// `y`, which is the surface the skin is drawn as.
#[must_use]
pub(super) fn body_at(rings: &[(f64, f64, f64)], y: f64) -> (f64, f64) {
  let Some(&(first, across, depth)) = rings.first() else {
    return (0.0, 0.0);
  };

  if y <= first {
    return (across, depth);
  }

  for pair in rings.windows(2) {
    let (low, high) = (pair[0], pair[1]);

    if y <= high.0 {
      let share = ((y - low.0) / (high.0 - low.0).max(f64::EPSILON)).clamp(0.0, 1.0);

      return (
        low.1 + (high.1 - low.1) * share,
        low.2 + (high.2 - low.2) * share,
      );
    }
  }

  let last = rings[rings.len() - 1];

  (last.1, last.2)
}
