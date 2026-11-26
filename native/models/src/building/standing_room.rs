//! Where a walker can stand on one floor of a building, and how much of it can be
//! walked to from a given place.

use crate::model::Collider;
use crate::number::{real, whole};

use super::building_plan::{BuildingPlan, NEWEL_RADIUS};
use super::furnishing::floor_collider;

/// How close to something solid the middle of a walker may come, in metres: the
/// avatar's radius in the game's own collision.
pub const WALKER_RADIUS: f64 = rules::interiors::AVATAR_RADIUS;

/// Spacing of the points a floor is tried at, in metres. The narrowest way through is a
/// house doorway, 1.066 m wide, which leaves a walker's middle 0.226 m of play; at 0.1 m
/// at least two points always lie in it.
const WALK_STEP: f64 = 0.1;

/// One floor of a building as a grid of points, each open or blocked to a walker's
/// middle.
#[derive(Debug, Clone, PartialEq)]
pub struct StandingRoom {
  /// The x of the first column of points.
  west: f64,
  /// The z of the first row of points.
  north: f64,
  /// How many points there are across.
  columns: usize,
  /// How many rows of points there are.
  rows: usize,
  /// One flag per point, row by row: true where a walker can stand.
  open: Vec<bool>,
}

/// What can be walked to from one place on a floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
  /// The floor that was walked.
  room: StandingRoom,
  /// One flag per point of the floor: true where the walk got to.
  reached: Vec<bool>,
  /// The share of the floor's open points that were reached, 0–1.
  pub share: f64,
}

impl StandingRoom {
  /// The point nearest (`x`, `z`), as its place in the grid, or `None` outside the grid.
  fn cell(&self, x: f64, z: f64) -> Option<usize> {
    let (column, row) = (
      (x - self.west) / WALK_STEP + 0.5,
      (z - self.north) / WALK_STEP + 0.5,
    );

    (column >= 0.0 && row >= 0.0 && whole(column) < self.columns && whole(row) < self.rows)
      .then(|| whole(row) * self.columns + whole(column))
  }

  /// True when a walker's middle cannot be at (`x`, `z`): it is outside the floor, in a
  /// wall or within a walker's radius of something solid.
  #[must_use]
  pub fn blocked(&self, x: f64, z: f64) -> bool {
    self.cell(x, z).is_none_or(|at| !self.open[at])
  }

  /// Walks the floor from (`x`, `z`), a step at a time north, south, east and west, and
  /// says what was reached. A start that is blocked reaches nothing.
  #[must_use]
  pub fn walk_from(&self, x: f64, z: f64) -> Walk {
    let mut reached = vec![false; self.open.len()];
    let mut queue = Vec::new();

    if let Some(start) = self.cell(x, z)
      && self.open[start]
    {
      reached[start] = true;
      queue.push(start);
    }

    while let Some(at) = queue.pop() {
      let (column, row) = (at % self.columns, at / self.columns);
      let neighbours = [
        (column > 0).then(|| at - 1),
        (column + 1 < self.columns).then(|| at + 1),
        (row > 0).then(|| at - self.columns),
        (row + 1 < self.rows).then(|| at + self.columns),
      ];

      for next in neighbours.into_iter().flatten() {
        if self.open[next] && !reached[next] {
          reached[next] = true;
          queue.push(next);
        }
      }
    }

    let open = self.open.iter().filter(|&&open| open).count();
    let got = reached.iter().filter(|&&reached| reached).count();

    Walk {
      room: self.clone(),
      reached,
      share: if open == 0 {
        0.0
      } else {
        real(got) / real(open)
      },
    }
  }

  /// How many points of the floor are open.
  #[must_use]
  pub fn open_points(&self) -> usize {
    self.open.iter().filter(|&&open| open).count()
  }
}

impl Walk {
  /// True when the walk got to (`x`, `z`).
  #[must_use]
  pub fn reaches(&self, x: f64, z: f64) -> bool {
    self.room.cell(x, z).is_some_and(|at| self.reached[at])
  }
}

impl BuildingPlan {
  /// Everything built into one storey that blocks a walker: the walls with their
  /// doorways, the stairs, a round tower's central post and, above the hearth's own
  /// floor, the chimney's stack.
  #[must_use]
  pub fn fixed_colliders(&self, storey: usize) -> Vec<Collider> {
    let mut colliders = self.wall_colliders(storey);
    let height = self.storeys.get(storey).copied().unwrap_or(0.0);
    let base = self.floor_level(storey);

    colliders.extend(self.stair_colliders(storey));

    // The post ends at the top floor, which no flight leaves.
    if self.footprint.is_round() && storey + 1 < self.storeys.len() {
      colliders.push(Collider {
        base,
        ..Collider::round(0.0, 0.0, NEWEL_RADIUS, height)
      });
    }

    if let Some(chimney) = &self.chimney
      && storey > 0
    {
      colliders.push(Collider {
        base,
        ..Collider::rect(
          chimney.x,
          chimney.z,
          chimney.side / 2.0,
          chimney.side / 2.0,
          height,
        )
      });
    }

    colliders
  }

  /// Everything on one storey that blocks a walker: what is built in, and every piece
  /// of furniture that stands on the floor.
  #[must_use]
  pub fn floor_colliders(&self, storey: usize) -> Vec<Collider> {
    let mut colliders = self.fixed_colliders(storey);

    colliders.extend(
      self
        .furniture
        .iter()
        .filter(|placed| placed.storey == storey)
        .filter_map(|placed| floor_collider(self, placed)),
    );
    colliders
  }

  /// Where a walker can stand on one storey: the floor inside the outside walls, less a
  /// walker's radius round everything [`BuildingPlan::floor_colliders`] lists.
  #[must_use]
  pub fn standing_room(&self, storey: usize) -> StandingRoom {
    let (west, east, north, south) = self.interior(storey);
    let columns = whole((east - west) / WALK_STEP).max(1);
    let rows = whole((south - north) / WALK_STEP).max(1);
    let inside = self.storey_radius(storey) - self.wall_thickness - WALKER_RADIUS;
    let round = self.footprint.is_round();
    let mut room = StandingRoom {
      west: west + WALK_STEP / 2.0,
      north: north + WALK_STEP / 2.0,
      columns,
      rows,
      open: Vec::with_capacity(columns * rows),
    };
    let point = |room: &StandingRoom, column: usize, row: usize| {
      (
        room.west + real(column) * WALK_STEP,
        room.north + real(row) * WALK_STEP,
      )
    };

    for row in 0..rows {
      for column in 0..columns {
        let (x, z) = point(&room, column, row);
        let within = if round {
          x.hypot(z) < inside
        } else {
          x - west > WALKER_RADIUS
            && east - x > WALKER_RADIUS
            && z - north > WALKER_RADIUS
            && south - z > WALKER_RADIUS
        };

        room.open.push(within);
      }
    }

    {
      for collider in self.floor_colliders(storey) {
        // Only the points in the box round the collider can be within reach of it.
        let (half_x, half_z) = collider.half_extent();
        let span = |middle: f64, half: f64, first: f64, count: usize| {
          let from = whole((middle - half - WALKER_RADIUS - first) / WALK_STEP);
          let to = whole((middle + half + WALKER_RADIUS - first) / WALK_STEP + 1.0).min(count);

          from.min(to)..to
        };

        for row in span(collider.z, half_z, room.north, rows) {
          for column in span(collider.x, half_x, room.west, columns) {
            let (x, z) = point(&room, column, row);

            if collider.blocks(x, z, WALKER_RADIUS) {
              room.open[row * columns + column] = false;
            }
          }
        }
      }
    }

    room
  }
}
