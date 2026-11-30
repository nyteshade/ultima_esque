//! The outline of a model seen from one side, as a grid of covered cells: what the
//! tests measure a crown's closure and a level of detail's faithfulness by.

use models::{Bounds, Mesh, Model};

use crate::support::{real, whole};

/// Which way a model is looked at, straight on and without perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Looking {
  /// From the south, at the model's front: across is east (x), up is up (y).
  South,
  /// From the east: across is south (z), up is up (y).
  East,
  /// From above: across is east (x), up the picture is north (-z).
  Above,
}

impl Looking {
  /// The three ways, for a test that looks from each.
  pub(crate) const ALL: [Self; 3] = [Self::South, Self::East, Self::Above];

  /// A point of the model as (across, up) in the picture, in metres.
  fn flat(self, [x, y, z]: [f64; 3]) -> (f64, f64) {
    match self {
      Self::South => (x, y),
      Self::East => (z, y),
      Self::Above => (x, -z),
    }
  }
}

/// What a model covers seen from one side: a grid of square cells, each covered or not.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Silhouette {
  /// Side of a cell, in metres.
  cell: f64,
  /// The picture's left edge and its foot, in metres.
  origin: (f64, f64),
  /// Cells across.
  columns: usize,
  /// Cells up.
  rows: usize,
  /// Whether each cell is covered, row by row from the foot.
  covered: Vec<bool>,
}

impl Silhouette {
  /// The outline of `model` seen `looking`, on cells `cell` metres across, within the
  /// box `within` (pass the box that holds every model to be compared, so their grids
  /// line up). A cell is covered when its middle is inside a triangle, as a pixel is.
  pub(crate) fn of(model: &Model, looking: Looking, cell: f64, within: &Bounds) -> Self {
    let (a, b) = (looking.flat(within.min), looking.flat(within.max));
    let origin = (a.0.min(b.0), a.1.min(b.1));
    let columns = whole(((a.0.max(b.0) - origin.0) / cell).ceil()) + 1;
    let rows = whole(((a.1.max(b.1) - origin.1) / cell).ceil()) + 1;
    let mut outline = Self {
      cell,
      origin,
      columns,
      rows,
      covered: vec![false; columns * rows],
    };
    let meshes = [&model.solid, &model.sheets].into_iter().chain(
      model
        .moving
        .iter()
        .flat_map(|part| [&part.mesh, &part.sheets]),
    );

    for mesh in meshes {
      outline.cover(mesh, looking);
    }

    outline
  }

  /// Marks every cell whose middle is inside a triangle of `mesh`.
  fn cover(&mut self, mesh: &Mesh, looking: Looking) {
    for [a, b, c] in mesh.triangles() {
      let [a, b, c] = [a, b, c].map(|point| {
        let (across, up) = looking.flat([point.x, point.y, point.z]);

        (
          (across - self.origin.0) / self.cell,
          (up - self.origin.1) / self.cell,
        )
      });
      let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);

      if area == 0.0 {
        continue;
      }

      let span = |low: f64, high: f64, most: usize| {
        (whole(low.floor()).min(most), whole(high.ceil()).min(most))
      };
      let (left, right) = span(a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0), self.columns);
      let (foot, top) = span(a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1), self.rows);

      for row in foot..top {
        for column in left..right {
          let (x, y) = (real(column) + 0.5, real(row) + 0.5);
          let wa = ((b.0 - x) * (c.1 - y) - (b.1 - y) * (c.0 - x)) / area;
          let wb = ((c.0 - x) * (a.1 - y) - (c.1 - y) * (a.0 - x)) / area;

          if wa >= 0.0 && wb >= 0.0 && wa + wb <= 1.0 {
            self.covered[row * self.columns + column] = true;
          }
        }
      }
    }
  }

  /// The area covered, in square metres.
  pub(crate) fn area(&self) -> f64 {
    real(self.covered.iter().filter(|&&cell| cell).count()) * self.cell * self.cell
  }

  /// The share, 0–1, of the cells whose middles `within` holds (given a cell's middle
  /// as metres across and up the picture) that are covered: how closed a crown is over
  /// the part of the picture it should fill. `None` when `within` holds no cell.
  pub(crate) fn share_covered(&self, within: impl Fn(f64, f64) -> bool) -> Option<f64> {
    let (mut held, mut covered) = (0_usize, 0_usize);

    for row in 0..self.rows {
      for column in 0..self.columns {
        let across = self.origin.0 + (real(column) + 0.5) * self.cell;
        let up = self.origin.1 + (real(row) + 0.5) * self.cell;

        if within(across, up) {
          held += 1;
          covered += usize::from(self.covered[row * self.columns + column]);
        }
      }
    }

    (held > 0).then(|| real(covered) / real(held))
  }

  /// The middle of what is covered, as metres across and up the picture; `None` when
  /// nothing is.
  pub(crate) fn middle(&self) -> Option<(f64, f64)> {
    let (mut count, mut across, mut up) = (0_usize, 0.0, 0.0);

    for row in 0..self.rows {
      for column in 0..self.columns {
        if self.covered[row * self.columns + column] {
          count += 1;
          across += real(column) + 0.5;
          up += real(row) + 0.5;
        }
      }
    }

    (count > 0).then(|| {
      (
        self.origin.0 + across / real(count) * self.cell,
        self.origin.1 + up / real(count) * self.cell,
      )
    })
  }

  /// How far out from `from` (metres across and up the picture) the outline lies along
  /// the way `angle` radians round from across: the farthest covered cell along the ray,
  /// in metres, stepping half a cell at a time. `None` when the ray meets nothing.
  pub(crate) fn reach(&self, from: (f64, f64), angle: f64) -> Option<f64> {
    let (step, (cos, sin)) = (self.cell / 2.0, (angle.cos(), angle.sin()));
    let longest = real(self.columns.max(self.rows)) * self.cell * 2.0;
    let mut farthest = None;
    let mut distance = 0.0;

    while distance < longest {
      let column = ((from.0 + cos * distance - self.origin.0) / self.cell).floor();
      let row = ((from.1 + sin * distance - self.origin.1) / self.cell).floor();

      if column >= 0.0 && row >= 0.0 {
        let (column, row) = (whole(column), whole(row));

        if column < self.columns && row < self.rows && self.covered[row * self.columns + column] {
          farthest = Some(distance);
        }
      }

      distance += step;
    }

    farthest
  }
}
