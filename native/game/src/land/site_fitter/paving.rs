//! Laying a settlement's paved ways.

use models::{Collider, Vec3, YardItem};

use super::super::footing::DRY_ABOVE_SEA;
use super::super::standing::Standing;
use super::super::subject::Subject;
use super::site_fitter::SiteFitter;

/// The longest slab a paved way is laid in, in metres. The ground's own grid is 2.5 m,
/// so a slab of 2.5 m lies on ground that is nearly flat under it, and can be tipped to
/// lie along it.
const SLAB: f64 = 2.5;

/// The most a slab's ground may differ from the flat it is laid as, in metres: the slab
/// is lifted by as much, so its edge may stand that far clear of the ground. Its own
/// flags stand 0.06 m proud, so twice that is a kerb and no more.
const SLAB_MOST_WARP: f64 = 0.12;

impl SiteFitter<'_, '_> {
  /// Lays a paved way `width` by `depth` metres with its middle at a place, square to
  /// the landmark, in slabs of [`SLAB`] at most, each tipped to lie along its own ground.
  /// A slab whose ground is wet or too uneven is left out. The whole way is kept clear
  /// of buildings.
  pub(in crate::land) fn paving(&mut self, x: f64, z: f64, width: f64, depth: f64, color: [u8; 3]) {
    let (across, along) = (
      (width / SLAB).ceil().max(1.0),
      (depth / SLAB).ceil().max(1.0),
    );
    let (wide, deep) = (width / across, depth / along);
    let slab = Subject::Yard(YardItem::Paving {
      width: wide,
      depth: deep,
      color,
    });
    let (map_x, map_z) = self.on_map(x, z);
    let mut column = 0.0;

    self.streets.push(
      Collider::rect(0.0, 0.0, width / 2.0, depth / 2.0, 0.0)
        .placed(self.turn, Vec3::new(map_x, 0.0, map_z)),
    );

    while column < across {
      let mut row = 0.0;

      while row < along {
        let (at_x, at_z) = self.on_map(
          x - width / 2.0 + (column + 0.5) * wide,
          z - depth / 2.0 + (row + 0.5) * deep,
        );
        let outline = Collider::rect(0.0, 0.0, wide / 2.0, deep / 2.0, 0.0)
          .placed(self.turn, Vec3::new(at_x, 0.0, at_z));
        let span = self.ground.span(&outline);
        let lean = self
          .ground
          .slopes(at_x, at_z, self.turn, wide / 2.0, deep / 2.0);
        let middle = self.ground.height(at_x, at_z);
        // The flat through the middle of the slab's ground, at its corners' heights.
        let flat_fall = lean.0.abs() * wide + lean.1.abs() * deep;
        let warp = (span.fall() - flat_fall).max(0.0);

        self.report.others.0 += 1;

        if span.low >= self.ground.sea() + DRY_ABOVE_SEA && warp <= SLAB_MOST_WARP {
          self.report.others.1 += 1;
          self.standings.push(Standing {
            lean,
            ..Standing::upright(slab.clone(), at_x, middle + warp, at_z, self.turn)
          });
        }

        row += 1.0;
      }

      column += 1.0;
    }
  }
}
