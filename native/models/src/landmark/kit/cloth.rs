//! Cloth: sheets that sag, hang and fly.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{index, real};
use crate::shape::Shape;

use super::kit::Kit;

impl Kit {
  /// Adds a sheet of cloth: `at` gives where the point `across` and `along` the cloth
  /// (each 0–1) hangs, and the sheet is cut `near.0` by `near.1` up close, so a sag or
  /// a fold is a curve.
  pub(crate) fn cloth(
    &mut self,
    near: (usize, usize),
    at: impl Fn(f64, f64) -> Vec3,
    paint: &Paint,
  ) {
    let (columns, rows) = (self.bands(near.0), self.bands(near.1));
    let mut shape = Shape::new();

    for row in 0..=rows {
      for column in 0..=columns {
        shape.point(at(real(column) / real(columns), real(row) / real(rows)));
      }
    }

    let corner = |column: usize, row: usize| index(row * (columns + 1) + column);

    for row in 0..rows {
      for column in 0..columns {
        shape.quad(
          corner(column, row),
          corner(column + 1, row),
          corner(column + 1, row + 1),
          corner(column, row + 1),
        );
      }
    }

    self.sheet_shaded(&shape, paint, Shading::Round);
  }
}
