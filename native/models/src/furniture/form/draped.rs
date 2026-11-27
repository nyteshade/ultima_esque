//! Hung cloth: an open sheet shaped by a rule.

use crate::math::Vec3;
use crate::number::{index, real};
use crate::shape::Shape;

/// An open sheet cut into `columns` by `rows` squares, each corner put where `place`
/// carries its shares (0–1) across and down the cloth, in metres: a hanging with folds,
/// a cloth over a table's edge. It has two faces and no inside, so it belongs in a
/// model's sheets.
pub(in crate::furniture) fn draped(
  columns: usize,
  rows: usize,
  place: impl Fn(f64, f64) -> Vec3,
) -> Shape {
  let (columns, rows) = (columns.max(1), rows.max(1));
  let mut shape = Shape::new();
  let across = index(columns + 1);

  for row in 0..=rows {
    for column in 0..=columns {
      shape.point(place(real(column) / real(columns), real(row) / real(rows)));
    }
  }

  for row in 0..index(rows) {
    for column in 0..index(columns) {
      let near = row * across + column;

      shape.quad(near, near + across, near + across + 1, near + 1);
    }
  }

  shape
}
