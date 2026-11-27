//! What a model shows from one of its six sides: the picture a coarser level's
//! stand-in is painted from.

use std::collections::BTreeSet;

use crate::math::Vec3;
use crate::mesh::{Bounds, Mesh, Vertex};
use crate::model::Model;
use crate::number::{real, whole};

/// Corners of a triangle.
const CORNERS: usize = 3;

/// A corner's place or normal as a vector.
pub(super) fn vector([x, y, z]: [f32; 3]) -> Vec3 {
  Vec3::new(f64::from(x), f64::from(y), f64::from(z))
}

/// One of the six sides a model is looked at from: along an axis, from its high or its
/// low end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Side {
  /// The axis looked along: 0 for x, 1 for y, 2 for z.
  axis: usize,
  /// 1 when the eye is at the axis's high end, -1 at its low end.
  toward: f64,
}

impl Side {
  /// The six sides: from the high and the low end of x, of y and of z.
  pub(super) const ALL: [Self; 6] = [
    Self::new(0, 1.0),
    Self::new(0, -1.0),
    Self::new(1, 1.0),
    Self::new(1, -1.0),
    Self::new(2, 1.0),
    Self::new(2, -1.0),
  ];

  /// The side along `axis` from its high (`toward` 1) or low (-1) end.
  const fn new(axis: usize, toward: f64) -> Self {
    Self { axis, toward }
  }

  /// The unit vector from the model toward the eye.
  pub(super) fn toward_eye(self) -> Vec3 {
    let mut parts = [0.0; CORNERS];

    parts[self.axis % CORNERS] = self.toward;

    Vec3::new(parts[0], parts[1], parts[2])
  }

  /// A point as the eye has it: across, up, and how near (larger is nearer), in metres.
  pub(super) fn flat(self, point: Vec3) -> (f64, f64, f64) {
    let parts = [point.x, point.y, point.z];

    (
      parts[(self.axis + 1) % CORNERS],
      parts[(self.axis + 2) % CORNERS],
      parts[self.axis % CORNERS] * self.toward,
    )
  }
}

/// What one cell of the picture shows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sight {
  /// How near the eye the surface is, in metres along the line of sight.
  nearness: f64,
  /// Its own colour, linear, before any light.
  color: [f64; 3],
}

/// A model seen from one side on square cells: in each cell, the colour of what is
/// nearest the eye. Solids are seen from outside only, sheets from both sides.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Seen {
  /// The side looked from.
  side: Side,
  /// The least across and up of the picture, in metres.
  low: (f64, f64),
  /// The width and the height of a cell, in metres.
  cell: (f64, f64),
  /// Cells across.
  columns: usize,
  /// Cells up.
  rows: usize,
  /// What each cell shows, row by row.
  cells: Vec<Option<Sight>>,
}

impl Seen {
  /// `model` seen from `side` within the box `within`, on a picture `cells` cells
  /// across and as many up whatever the box's shape there, so that a thin side (the
  /// edge of a stretch of paving, a few centimetres tall and many metres long) is seen
  /// as finely across its thinness as a broad one is.
  pub(super) fn of(model: &Model, side: Side, within: &Bounds, cells: f64) -> Self {
    let corners = [within.min, within.max].map(|[x, y, z]| side.flat(Vec3::new(x, y, z)));
    let low = (
      corners[0].0.min(corners[1].0),
      corners[0].1.min(corners[1].1),
    );
    let high = (
      corners[0].0.max(corners[1].0),
      corners[0].1.max(corners[1].1),
    );
    let largest = (high.0 - low.0).max(high.1 - low.1);
    let cell = (
      (high.0 - low.0).max(largest / MOST_STRETCH) / cells,
      (high.1 - low.1).max(largest / MOST_STRETCH) / cells,
    );
    let columns = whole(((high.0 - low.0) / cell.0).ceil()) + 1;
    let rows = whole(((high.1 - low.1) / cell.1).ceil()) + 1;
    let mut seen = Self {
      side,
      low,
      cell,
      columns,
      rows,
      cells: vec![None; columns * rows],
    };

    seen.draw(&model.solid, false);
    seen.draw(&model.sheets, true);

    for part in &model.moving {
      seen.draw(&part.mesh, false);
      seen.draw(&part.sheets, true);
    }

    seen
  }

  /// Draws one mesh into the picture, keeping in each cell what is nearest the eye.
  fn draw(&mut self, mesh: &Mesh, two_sided: bool) {
    let toward_eye = self.side.toward_eye();

    for triangle in mesh.indices.as_chunks::<CORNERS>().0 {
      let Some([a, b, c]) = corners(mesh, triangle) else {
        continue;
      };
      let points = [a, b, c].map(|vertex| vector(vertex.position));
      let front = (points[1] - points[0])
        .cross(points[2] - points[0])
        .dot(toward_eye)
        > 0.0;

      if !front && !two_sided {
        continue;
      }

      let lit = [a, b, c].map(|vertex| vertex.color.map(f64::from));
      let flat = points.map(|point| self.side.flat(point));
      let mut found = Vec::new();

      self.under(flat, |cell, weights| found.push((cell, weights)));

      for (cell, weights) in found {
        let nearness = flat[0].2 * weights[0] + flat[1].2 * weights[1] + flat[2].2 * weights[2];
        let Some(shown) = self.cells.get_mut(cell) else {
          continue;
        };

        if shown.is_none_or(|other| nearness > other.nearness) {
          *shown = Some(Sight {
            nearness,
            color: [0, 1, 2].map(|channel| {
              lit[0][channel] * weights[0]
                + lit[1][channel] * weights[1]
                + lit[2][channel] * weights[2]
            }),
          });
        }
      }
    }
  }

  /// Calls `each` with every cell whose middle lies under the triangle `flat` (as
  /// [`Side::flat`] gives its corners) and the weights of the three corners there.
  fn under(&self, flat: [(f64, f64, f64); 3], mut each: impl FnMut(usize, [f64; 3])) {
    let [p, q, r] = flat.map(|(across, up, _)| {
      (
        (across - self.low.0) / self.cell.0,
        (up - self.low.1) / self.cell.1,
      )
    });
    let area = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);

    if area == 0.0 {
      return;
    }

    let span = |low: f64, high: f64, most: usize| {
      (whole(low.floor()).min(most), whole(high.ceil()).min(most))
    };
    let (left, right) = span(p.0.min(q.0).min(r.0), p.0.max(q.0).max(r.0), self.columns);
    let (foot, top) = span(p.1.min(q.1).min(r.1), p.1.max(q.1).max(r.1), self.rows);

    for row in foot..top {
      for column in left..right {
        let (x, y) = (real(column) + MIDDLE, real(row) + MIDDLE);
        let wp = ((q.0 - x) * (r.1 - y) - (q.1 - y) * (r.0 - x)) / area;
        let wq = ((r.0 - x) * (p.1 - y) - (r.1 - y) * (p.0 - x)) / area;
        let wr = 1.0 - wp - wq;

        if wp >= 0.0 && wq >= 0.0 && wr >= 0.0 {
          each(row * self.columns + column, [wp, wq, wr]);
        }
      }
    }
  }

  /// The cells under the triangle `points` of a stand-in where that triangle is what
  /// `own` (the stand-in itself, seen from the same side on the same cells) shows, so
  /// that a face half hidden behind another part is matched where it is seen; where
  /// it is seen nowhere, every cell under it, and for a triangle too thin to hold a
  /// cell's middle, the cell its own middle falls in.
  pub(super) fn shown_under(&self, points: [Vec3; 3], own: &Self) -> Vec<usize> {
    let flat = points.map(|point| self.side.flat(point));
    let (mut shown, mut any) = (Vec::new(), Vec::new());

    self.under(flat, |cell, weights| {
      let nearness = flat[0].2 * weights[0] + flat[1].2 * weights[1] + flat[2].2 * weights[2];
      let hidden = own
        .cells
        .get(cell)
        .copied()
        .flatten()
        .is_some_and(|other| other.nearness > nearness + SAME_DEPTH);

      any.push(cell);

      if !hidden {
        shown.push(cell);
      }
    });

    if !shown.is_empty() {
      return shown;
    }

    if !any.is_empty() {
      return any;
    }

    let third = 1.0 / real(CORNERS);
    let across = (flat[0].0 + flat[1].0 + flat[2].0) * third;
    let up = (flat[0].1 + flat[1].1 + flat[2].1) * third;
    let column = whole((across - self.low.0) / self.cell.0);
    let row = whole((up - self.low.1) / self.cell.1);

    if across < self.low.0 || up < self.low.1 || column >= self.columns || row >= self.rows {
      return Vec::new();
    }

    vec![row * self.columns + column]
  }

  /// How many cells across and up a patch `size` metres square spans: at least one.
  pub(super) fn patch(&self, size: f64) -> (usize, usize) {
    (
      whole(size / self.cell.0).max(1),
      whole(size / self.cell.1).max(1),
    )
  }

  /// The mean colours this picture and `own` (another model seen from the same side on
  /// the same cells) show over the patches, `patch` cells across and up, that hold
  /// `cells`; `None` where either shows nothing there.
  pub(super) fn patch_means(
    &self,
    own: &Self,
    cells: &[usize],
    patch: (usize, usize),
  ) -> Option<([f64; 3], [f64; 3])> {
    let patches: BTreeSet<(usize, usize)> = cells
      .iter()
      .map(|cell| (cell % self.columns / patch.0, cell / self.columns / patch.1))
      .collect();
    let (mut here, mut there) = (Tally::default(), Tally::default());

    for (column, row) in patches {
      for up in row * patch.1..((row + 1) * patch.1).min(self.rows) {
        for across in column * patch.0..((column + 1) * patch.0).min(self.columns) {
          let cell = up * self.columns + across;

          if let Some(Some(sight)) = self.cells.get(cell) {
            here.add(sight.color);
          }

          if let Some(Some(sight)) = own.cells.get(cell) {
            there.add(sight.color);
          }
        }
      }
    }

    Some((here.mean()?, there.mean()?))
  }
}

/// Two surfaces nearer than this along a line of sight are one surface, in metres: a
/// thousandth of a millimetre, far finer than any part and far coarser than the
/// rounding of a metre-sized number.
const SAME_DEPTH: f64 = 1e-6;

/// How many times longer than it is high, or the other way, a cell of a picture may
/// be: a picture of a side with no depth at all (a sheet seen edge on) is not cut into
/// cells of no height.
const MOST_STRETCH: f64 = 1000.0;

/// Where a cell's middle is, in cells from its corner.
const MIDDLE: f64 = 0.5;

/// A running sum of colours.
#[derive(Debug, Clone, Copy, Default)]
struct Tally {
  /// The sum of the colours added.
  sum: [f64; 3],
  /// How many were added.
  count: usize,
}

impl Tally {
  /// Adds one colour.
  fn add(&mut self, color: [f64; 3]) {
    for (sum, channel) in self.sum.iter_mut().zip(color) {
      *sum += channel;
    }

    self.count += 1;
  }

  /// The mean of what was added, or `None` when nothing was.
  fn mean(&self) -> Option<[f64; 3]> {
    (self.count > 0).then(|| self.sum.map(|sum| sum / real(self.count)))
  }
}

/// The three corners a triangle of `mesh` names, or `None` if it names one the mesh
/// does not have.
pub(super) fn corners<'mesh>(mesh: &'mesh Mesh, triangle: &[u32]) -> Option<[&'mesh Vertex; 3]> {
  let corner = |at: usize| mesh.vertices.get(usize::try_from(*triangle.get(at)?).ok()?);

  Some([corner(0)?, corner(1)?, corner(2)?])
}
