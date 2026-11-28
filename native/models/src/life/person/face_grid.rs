//! Where the rings and segments of the skull's grid fall: evenly, except up close, where
//! the extra ones are spent on the face.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::number::real;

/// Rings from chin to crown up close: enough that a lip line, a nostril and the lid
/// crease each fall between two rings, with the face's own band given most of them.
pub(super) const FINE_RINGS: usize = 80;

/// Segments round the head up close: enough that the front of the face is cut into
/// squares about three millimetres across.
pub(super) const FINE_SEGMENTS: usize = 76;

/// How far round from the face the fine bands run, in radians: from one temple, past the
/// eyes and the nose, to the other, and no further. Behind it the skull is covered by
/// hair and a coarser band will do.
const FINE_ROUND: f64 = 1.25;

/// The share of the segments spent across the front of the face, both sides together: the
/// rest go round the back of the skull.
const FINE_FRONT_SHARE: f64 = 0.68;

/// Where the bands of rings begin and end, as shares of the way from the bottom of the
/// head to the top and as places on the head in shares of its half height: the chin, the
/// mouth, the brow, and the crown.
const FINE_STOPS: [(f64, f64); 5] = [
  (0.0, -1.0),
  (0.395, NOSE_BAND_BELOW),
  (0.592, EYE_BAND_BELOW),
  (0.855, FINE_ABOVE),
  (1.0, 1.0),
];

/// Where the band of the finest rings ends on the head, as a share of its half height:
/// above the mouth, under the bone of the nose, where its underside runs back to the lip.
const NOSE_BAND_BELOW: f64 = -0.6;

/// Where the band of rings across the eyes begins, as a share of the head's half height:
/// under the socket, so that the wall of the socket is cut by several rings.
const EYE_BAND_BELOW: f64 = -0.15;

/// Where the rings that cross the brow begin, as a share of the head's half height.
const FINE_ABOVE: f64 = 0.2;

/// True where the fine bands across the face are used: the level seen up close, itself and
/// not a coarser rung of it.
pub(super) fn fine(detail: &Detail) -> bool {
  detail.lod == Lod::Near && detail.coarser <= 1.0
}

/// How many rings the skull is cut into: the level's own, or up close the fine count.
pub(super) fn rings(detail: &Detail, near: usize) -> usize {
  if fine(detail) {
    FINE_RINGS
  } else {
    detail.bands(near).max(2)
  }
}

/// How many segments the skull is cut into: the level's own, or up close the fine count.
pub(super) fn segments(detail: &Detail, near: usize) -> usize {
  if fine(detail) {
    FINE_SEGMENTS
  } else {
    detail.sides(near)
  }
}

/// How far up the head ring `ring` of `rings` sits, as a share of the half height, from
/// -1 at the bottom to 1 at the top. Evenly, except up close, where the bands that cross
/// the face are nearer together.
pub(super) fn up(fine: bool, rings: usize, ring: usize) -> f64 {
  let along = real(ring) / real(rings);

  if !fine {
    return along * 2.0 - 1.0;
  }

  banded(along, &FINE_STOPS, -1.0, 1.0)
}

/// The angle round from the face of segment `segment` of `segments`, in radians from 0 to
/// a full turn. Evenly, except up close, where the segments across the face are nearer
/// together and those round the back of the skull further apart.
pub(super) fn azimuth(fine: bool, segments: usize, segment: usize) -> f64 {
  let along = real(segment) / real(segments);

  if !fine {
    return TAU * along;
  }

  // From the face, out to one side, and back again: the grid is the same either side of
  // the middle of the face, so the head's two halves are cut alike.
  let from_face = along.min(1.0 - along) * 2.0;
  let front = FINE_FRONT_SHARE / 2.0;
  let turned = banded(
    from_face,
    &[(front, FINE_ROUND / TAU), (1.0, 0.5)],
    0.0,
    0.5,
  ) * TAU;

  if along <= 0.5 { turned } else { TAU - turned }
}

/// `along`, a share of the way from 0 to 1, placed on the line from `low` to `high` such
/// that a share of the way through each stop of `stops` (a share of the way, and the
/// value at that share) is spent on the stretch of `along` up to it. Even between stops.
fn banded(along: f64, stops: &[(f64, f64)], low: f64, high: f64) -> f64 {
  let mut from = (0.0, low);

  for &(share, value) in stops {
    if along <= share {
      let used = (along - from.0) / (share - from.0).max(f64::MIN_POSITIVE);

      return from.1 + (value - from.1) * used.clamp(0.0, 1.0);
    }

    from = (share, value);
  }

  let used = ((along - from.0) / (1.0 - from.0).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);

  from.1 + (high - from.1) * used
}
