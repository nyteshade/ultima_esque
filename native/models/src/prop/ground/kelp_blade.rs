//! One blade of giant kelp, and the gas bladder at its foot.

use crate::math::{Frame, Vec3};
use crate::shape::{Shape, lathe};

use super::arc::ArcPoint;

/// Width of a blade where it leaves its bladder, as a share of its widest.
const ROOT_SHARE: f64 = 0.2;

/// Where along a blade it is widest, as a share of its length: a kelp blade swells
/// quickly from its bladder and then tapers the rest of the way.
const WIDEST_AT: f64 = 0.25;

/// Where across a blade its two inner folds lie, as a share of its half width.
const INNER_SHARE: f64 = 0.35;

/// How far the inner folds of a blade stand out of its plane, as a share of how far
/// its frilled edge does, and to the other side: the corrugation of a kelp blade.
const WRINKLE_SHARE: f64 = 0.4;

/// The outline of a blade: its width at `share` of the way along, as a share of its
/// widest.
pub(super) fn blade_width(share: f64) -> f64 {
  if share < WIDEST_AT {
    ROOT_SHARE + (1.0 - ROOT_SHARE) * share / WIDEST_AT
  } else {
    (1.0 - share) / (1.0 - WIDEST_AT)
  }
}

/// A blade along `stations`, `width` metres at its widest and ending in a point: four
/// facets across, its edges frilled up and down by `ruffle` metres from station to
/// station and its inner folds wrinkled the other way.
pub(super) fn frilled_blade(stations: &[ArcPoint], width: f64, ruffle: f64) -> Shape {
  let mut shape = Shape::new();
  let Some((tip, body)) = stations.split_last() else {
    return shape;
  };
  let rows: Vec<[u32; 4]> = body
    .iter()
    .enumerate()
    .map(|(row, station)| {
      let half = width / 2.0 * blade_width(station.share);
      // The frill goes up at one station and down at the next, opposite on each edge.
      let lift = if row % 2 == 0 { ruffle } else { -ruffle } * blade_width(station.share);
      let mut at = |across: f64, over: f64| {
        shape.point(station.at + station.across * (half * across) + station.over * over)
      };

      [
        at(-1.0, lift),
        at(-INNER_SHARE, -lift * WRINKLE_SHARE),
        at(INNER_SHARE, lift * WRINKLE_SHARE),
        at(1.0, -lift),
      ]
    })
    .collect();
  let end = shape.point(tip.at);

  for pair in rows.windows(2) {
    if let [near, far] = pair {
      for column in 0..3 {
        shape.quad(near[column], near[column + 1], far[column + 1], far[column]);
      }
    }
  }

  if let Some(last) = rows.last() {
    for column in 0..3 {
      shape.triangle(last[column], last[column + 1], end);
    }
  }

  shape
}

/// The stations of a blade turned about its own line by `roll` radians, so the blade
/// shows its face to the side instead of lying level: a blade in moving water twists.
pub(super) fn rolled(stations: &[ArcPoint], roll: f64) -> Vec<ArcPoint> {
  let (sin, cos) = roll.sin_cos();

  stations
    .iter()
    .map(|station| ArcPoint {
      across: station.across * cos + station.over * sin,
      over: station.over * cos - station.across * sin,
      ..*station
    })
    .collect()
}

/// A gas bladder (pneumatocyst): a closed pear `length` metres long and `radius` at its
/// widest, its narrow end at `foot` and its length along `toward` (one metre long).
pub(super) fn bladder(foot: Vec3, toward: Vec3, length: f64, radius: f64, sides: usize) -> Shape {
  let profile: Vec<(f64, f64)> = PEAR
    .iter()
    .map(|&(wide, along)| (radius * wide, length * along))
    .collect();

  lathe(&profile, sides).placed(&Frame::along(toward, foot))
}

/// The outline of a bladder from its narrow end to its blunt one: radius and distance
/// along, as shares of its greatest radius and its length. A pear, widest past the
/// middle.
const PEAR: [(f64, f64); 6] = [
  (0.0, 0.0),
  (0.3, 0.12),
  (0.75, 0.4),
  (1.0, 0.65),
  (0.8, 0.9),
  (0.0, 1.0),
];
