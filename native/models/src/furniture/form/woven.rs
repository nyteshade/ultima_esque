//! A woven pattern: a flat web of small squares, each its own colour.

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

/// The face of a woven cloth, cut into `columns` by `rows` squares and sorted by
/// colour: `place` carries shares (0–1) across and along the cloth to where that point
/// of it lies, and `pick` says which of `colors` paints the square whose middle is at
/// those shares. Returns one open sheet per colour, in order, each holding that
/// colour's squares: a rug's pattern, a hanging's device. A pick past the last colour
/// takes the last.
pub(in crate::furniture) fn woven(
  columns: usize,
  rows: usize,
  colors: usize,
  place: impl Fn(f64, f64) -> Vec3,
  pick: impl Fn(f64, f64) -> usize,
) -> Vec<Shape> {
  let (columns, rows) = (columns.max(1), rows.max(1));
  let mut sheets = vec![Shape::new(); colors.max(1)];
  let last = sheets.len() - 1;

  for row in 0..rows {
    for column in 0..columns {
      let (from_u, to_u) = (
        real(column) / real(columns),
        real(column + 1) / real(columns),
      );
      let (from_v, to_v) = (real(row) / real(rows), real(row + 1) / real(rows));
      let color = pick((from_u + to_u) / 2.0, (from_v + to_v) / 2.0).min(last);
      let Some(sheet) = sheets.get_mut(color) else {
        continue;
      };
      let corners = [
        sheet.point(place(from_u, from_v)),
        sheet.point(place(from_u, to_v)),
        sheet.point(place(to_u, to_v)),
        sheet.point(place(to_u, from_v)),
      ];

      sheet.quad(corners[0], corners[1], corners[2], corners[3]);
    }
  }

  sheets
}
