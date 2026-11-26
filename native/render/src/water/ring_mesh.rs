//! The flat band one ring on the water is drawn as.

use std::f64::consts::TAU;

use crate::narrow::narrow;

/// A ring of radius 1 lying flat, ready to upload: a band from its inner edge to its outer,
/// with straight sides. Plain data, built without a GPU. Each ring on the water is this,
/// made as large as the ring has spread. The same shape as the `RingGeometry` of
/// ripples.js.
#[derive(Debug, Clone, PartialEq)]
pub struct RingMesh {
  /// The corners, in pairs round the ring, inner then outer: each as east and south of the
  /// ring's middle, the outer ones at a distance of 1.
  pub corners: Vec<[f32; 2]>,
  /// The triangles, three corners each, two to a side.
  pub indices: Vec<u16>,
}

impl RingMesh {
  /// A band whose inner edge is `band` of its outer radius, 0–1, with `sides` straight
  /// sides. Fewer than three sides make no ring, and so an empty mesh; so do more than a
  /// 16-bit index can name the corners of.
  #[must_use]
  pub fn build(band: f64, sides: u32) -> Self {
    let mut mesh = Self {
      corners: Vec::new(),
      indices: Vec::new(),
    };
    // Two corners to a side.
    let Some(sides) = u16::try_from(sides)
      .ok()
      .filter(|sides| (3..=u16::MAX / 2).contains(sides))
    else {
      return mesh;
    };

    for side in 0..sides {
      let (south, east) = (f64::from(side) / f64::from(sides) * TAU).sin_cos();
      let (inner, outer) = (side * 2, side * 2 + 1);
      // The last side joins the first.
      let (next_inner, next_outer) = ((inner + 2) % (sides * 2), (outer + 2) % (sides * 2));

      mesh
        .corners
        .push([narrow(east * band), narrow(south * band)]);
      mesh.corners.push([narrow(east), narrow(south)]);
      mesh
        .indices
        .extend([inner, outer, next_inner, next_inner, outer, next_outer]);
    }

    mesh
  }
}
