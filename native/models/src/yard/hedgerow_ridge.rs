//! A stretch of hedgerow as it is seen from beyond half a kilometre: one ridge whose
//! top rises and falls with the hedge's billows, in a handful of faces.

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::billow::Billow;

/// How high the ridge's shoulders are, as a share of its top: the hedge's rounded
/// sides.
const SHOULDER: f64 = 0.7;

/// How wide the ridge is at its foot, as a share of its width at the shoulders: the
/// billows round in under themselves to the stems, and their undersides are in shade.
const FOOT: f64 = 0.8;

/// How thick the ridge is at its shoulders, as a share of the thickest billow at each
/// cross-section: from above it covers what the billows cover, gaps between them and
/// all.
const THICK: f64 = 0.9;

/// The ridge standing for `billows`, drawn through `stations` cross-sections: as long
/// as they reach, about as thick as they are and never thinner than `depth`, its top at each cross-section the highest
/// billow there. Each span between two cross-sections is 10 triangles, each end 3.
pub(super) fn horizon_ridge(billows: &[Billow], depth: f64, stations: usize) -> Shape {
  let stations = stations.max(2);
  let west = billows
    .iter()
    .map(|billow| billow.middle.x - billow.reach.x)
    .fold(f64::INFINITY, f64::min);
  let east = billows
    .iter()
    .map(|billow| billow.middle.x + billow.reach.x)
    .fold(f64::NEG_INFINITY, f64::max);
  let step = (east - west) / real(stations - 1);
  let mut shape = Shape::new();
  let mut rings: Vec<[u32; 5]> = Vec::new();

  for station in 0..stations {
    let x = west + step * real(station);
    let near = billows
      .iter()
      .filter(|billow| (billow.middle.x - x).abs() <= billow.reach.x.max(step / 2.0));
    let top = near.clone().map(Billow::top).fold(0.0, f64::max);
    let half = near
      .map(|billow| billow.middle.z.abs() + billow.reach.z)
      .fold(0.0, f64::max)
      .max(depth / 2.0)
      * THICK;
    // Round the section from one foot over the top to the other: foot, shoulder, top,
    // shoulder, foot.
    let outline = [
      (-half * FOOT, 0.0),
      (-half, top * SHOULDER),
      (0.0, top),
      (half, top * SHOULDER),
      (half * FOOT, 0.0),
    ];

    rings.push(outline.map(|(z, y)| shape.point(Vec3::new(x, y, z))));
  }

  for pair in rings.windows(2) {
    let (here, next) = (pair[0], pair[1]);

    for corner in 0..here.len() {
      let after = (corner + 1) % here.len();

      shape.quad(here[corner], here[after], next[after], next[corner]);
    }
  }

  if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
    // The two ends, each wound to face out along the hedge.
    for fan in 1..first.len() - 1 {
      shape.triangle(first[0], first[fan + 1], first[fan]);
      shape.triangle(last[0], last[fan], last[fan + 1]);
    }
  }

  shape
}
