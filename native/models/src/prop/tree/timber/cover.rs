//! How much of the view a set of triangles covers, seen straight on along an axis.

use crate::math::Vec3;
use crate::number::{real, whole};

/// The most cells the grid may have along a side: a crown 100 m across on quarter-metre
/// cells, far more than any tree, so a wild point cannot ask for a grid without end.
const MOST_CELLS: usize = 400;

/// The area, in square metres, that `triangles` cover seen straight on, counted on a
/// grid of square cells `cell` metres across: a cell is covered when its middle is
/// behind a triangle. `flat` gives a point's place in the view (for a look from above,
/// east and south). What a stand-in is measured against the level it stands in for by.
pub(in crate::prop::tree) fn cover(
  triangles: &[[Vec3; 3]],
  cell: f64,
  flat: impl Fn(Vec3) -> (f64, f64),
) -> f64 {
  let (mut low, mut high) = (
    (f64::INFINITY, f64::INFINITY),
    (f64::NEG_INFINITY, f64::NEG_INFINITY),
  );

  for &corner in triangles.iter().flatten() {
    let (across, up) = flat(corner);

    low = (low.0.min(across), low.1.min(up));
    high = (high.0.max(across), high.1.max(up));
  }

  if !(low.0.is_finite() && high.0.is_finite()) || cell <= 0.0 {
    return 0.0;
  }

  let columns = (whole((high.0 - low.0) / cell) + 1).min(MOST_CELLS);
  let rows = (whole((high.1 - low.1) / cell) + 1).min(MOST_CELLS);
  let mut covered = vec![false; columns * rows];

  for [a, b, c] in triangles {
    let [a, b, c] = [a, b, c].map(|&corner| {
      let (across, up) = flat(corner);

      ((across - low.0) / cell, (up - low.1) / cell)
    });
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);

    if area == 0.0 {
      continue;
    }

    let span =
      |least: f64, most: f64, cells: usize| (whole(least).min(cells), (whole(most) + 1).min(cells));
    let (left, right) = span(a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0), columns);
    let (near, far) = span(a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1), rows);

    for row in near..far {
      for column in left..right {
        let (x, y) = (real(column) + 0.5, real(row) + 0.5);
        let first = ((b.0 - x) * (c.1 - y) - (b.1 - y) * (c.0 - x)) / area;
        let second = ((c.0 - x) * (a.1 - y) - (c.1 - y) * (a.0 - x)) / area;

        if first >= 0.0 && second >= 0.0 && first + second <= 1.0 {
          covered[row * columns + column] = true;
        }
      }
    }
  }

  real(covered.iter().filter(|&&cell| cell).count()) * cell * cell
}
