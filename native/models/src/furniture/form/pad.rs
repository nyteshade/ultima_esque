//! Pads: a slab whose top and underside are each shaped by a rule.

use crate::math::Vec3;
use crate::number::{index, real};
use crate::shape::Shape;

use super::faced_out::faced_out;

/// A closed slab cut into `columns` by `rows` squares. `top` and `bottom` each carry a
/// place on the slab, as shares (0–1) across and along it, to where its upper and its
/// under face are, in metres: a mattress that sags, a blanket in folds, a heap, a
/// saddle. The two faces must not meet at the rim, or the rim would have no height.
pub(in crate::furniture) fn pad(
  columns: usize,
  rows: usize,
  top: impl Fn(f64, f64) -> Vec3,
  bottom: impl Fn(f64, f64) -> Vec3,
) -> Shape {
  let (columns, rows) = (columns.max(1), rows.max(1));
  let mut shape = Shape::new();
  let across = index(columns + 1);
  let layer = across * index(rows + 1);

  for face in [&top as &dyn Fn(f64, f64) -> Vec3, &bottom] {
    for row in 0..=rows {
      for column in 0..=columns {
        shape.point(face(real(column) / real(columns), real(row) / real(rows)));
      }
    }
  }

  let upper = |column: usize, row: usize| index(row) * across + index(column);
  let under = |column: usize, row: usize| layer + upper(column, row);

  for row in 0..rows {
    for column in 0..columns {
      shape.quad(
        upper(column, row),
        upper(column, row + 1),
        upper(column + 1, row + 1),
        upper(column + 1, row),
      );
      shape.quad(
        under(column, row),
        under(column + 1, row),
        under(column + 1, row + 1),
        under(column, row + 1),
      );
    }
  }

  for column in 0..columns {
    shape.quad(
      upper(column, 0),
      upper(column + 1, 0),
      under(column + 1, 0),
      under(column, 0),
    );
    shape.quad(
      upper(column + 1, rows),
      upper(column, rows),
      under(column, rows),
      under(column + 1, rows),
    );
  }

  for row in 0..rows {
    shape.quad(
      upper(0, row + 1),
      upper(0, row),
      under(0, row),
      under(0, row + 1),
    );
    shape.quad(
      upper(columns, row),
      upper(columns, row + 1),
      under(columns, row + 1),
      under(columns, row),
    );
  }

  faced_out(shape)
}
