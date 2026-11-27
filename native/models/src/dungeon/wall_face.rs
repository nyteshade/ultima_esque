//! The faces of a dungeon level's walls: where rock or masonry meets the open floor.

use rules::interiors::dungeon::{CELL, GRID};

use crate::math::Vec3;

use super::dungeon_level::DungeonLevel;

/// One cell-wide face of wall, seen from the open cell it bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct WallFace {
  /// The middle of the face's foot, on the wall's plane, in metres.
  pub(super) foot: Vec3,
  /// Which way the face looks: into the open cell, one metre long.
  pub(super) inward: Vec3,
  /// A number that is the face's own, to seed what is built on it.
  pub(super) number: u32,
}

impl WallFace {
  /// The direction along the face, to the left of someone looking at it from the
  /// open cell... which is to the right of the way the face looks.
  pub(super) fn along(&self) -> Vec3 {
    Vec3::Y.cross(self.inward)
  }
}

/// The four ways from a cell to its neighbours: east, south, west, north.
pub(super) const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The middle of a cell's floor, in metres.
pub(super) fn cell_middle(column: i32, row: i32) -> Vec3 {
  let half = f64::from(GRID) * CELL / 2.0;

  Vec3::new(
    -half + (f64::from(column) + 0.5) * CELL,
    0.0,
    -half + (f64::from(row) + 0.5) * CELL,
  )
}

/// Every open cell of a level: its column and row.
pub(super) fn open_cells(level: &DungeonLevel) -> Vec<(i32, i32)> {
  (0..GRID)
    .flat_map(|row| (0..GRID).map(move |column| (column, row)))
    .filter(|&(column, row)| level.layout.open_at(column, row))
    .collect()
}

/// Every face of wall that bounds an open cell of a level.
pub(super) fn wall_faces(level: &DungeonLevel) -> Vec<WallFace> {
  let mut faces = Vec::new();

  for (column, row) in open_cells(level) {
    for (way, (dx, dz)) in WAYS.into_iter().enumerate() {
      if level.layout.open_at(column + dx, row + dz) {
        continue;
      }

      let toward = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
      let cell = u32::try_from(row * GRID + column).unwrap_or(0);

      faces.push(WallFace {
        foot: cell_middle(column, row) + toward * (CELL / 2.0),
        inward: -toward,
        number: cell * 4 + u32::try_from(way).unwrap_or(0),
      });
    }
  }

  faces
}
