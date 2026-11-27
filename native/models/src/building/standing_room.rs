//! Where a walker can stand on one floor of a building, and how much of it can be
//! walked to from a given place.

use crate::model::Collider;
use crate::number::{real, whole};

use super::building_plan::{BuildingPlan, NEWEL_RADIUS};
use super::furnishing::floor_collider;
use super::solids::WALKER_HEIGHT;

/// How close to something solid the middle of a walker may come, in metres: the
/// avatar's radius in the game's own collision.
pub const WALKER_RADIUS: f64 = rules::interiors::AVATAR_RADIUS;

/// Spacing of the points a floor is tried at, in metres: a hand's breadth, fine enough
/// to find the way round furniture. A doorway leaves a walker's middle only the few
/// centimetres between its frame's stops and the walker's own width, less than this, so
/// the line through the middle of every doorway is tried as well.
const WALK_STEP: f64 = 0.1;

/// Height of a standing adult's shoulders, as a share of their own height: 0.82
/// (Drillis and Contini's body segment lengths), 1.43 m of 1.75.
const SHOULDER_SHARE: f64 = 0.82;

/// Two lines of points closer than this are one, in metres.
const SAME_LINE: f64 = 1e-6;

/// One floor of a building as a grid of points, each open or blocked to a walker's
/// middle.
#[derive(Debug, Clone, PartialEq)]
pub struct StandingRoom {
  /// The x of each column of points, ascending.
  xs: Vec<f64>,
  /// The z of each row of points, ascending.
  zs: Vec<f64>,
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
  /// The line of `lines` nearest `value`, or `None` when `value` lies more than a step
  /// outside them.
  fn nearest_line(lines: &[f64], value: f64) -> Option<usize> {
    let after = lines.partition_point(|&line| line < value);
    let nearest = [after.checked_sub(1), (after < lines.len()).then_some(after)]
      .into_iter()
      .flatten()
      .min_by(|&a, &b| {
        (lines[a] - value)
          .abs()
          .total_cmp(&(lines[b] - value).abs())
      })?;

    ((lines[nearest] - value).abs() <= WALK_STEP).then_some(nearest)
  }

  /// The point nearest (`x`, `z`), as its place in the grid, or `None` outside the grid.
  fn cell(&self, x: f64, z: f64) -> Option<usize> {
    let column = Self::nearest_line(&self.xs, x)?;
    let row = Self::nearest_line(&self.zs, z)?;

    Some(row * self.columns + column)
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
  /// doorways, the stairs, a round tower's central post, above the hearth's own floor
  /// the chimney's stack and, on the top storey, the low undersides of a pitched roof
  /// ([`BuildingPlan::eaves_strips`]).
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

    // Under a pitched roof the top storey's floor along the eaves is not standing room.
    if storey + 1 == self.storeys.len() {
      colliders.extend(self.eaves_strips());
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
    let inside = self.storey_radius(storey) - self.wall_thickness - WALKER_RADIUS;
    let round = self.footprint.is_round();
    let lines = |from: f64, to: f64, extra: Vec<f64>| -> Vec<f64> {
      let count = whole((to - from) / WALK_STEP).max(1);
      let mut lines: Vec<f64> = (0..count)
        .map(|at| from + WALK_STEP / 2.0 + real(at) * WALK_STEP)
        .chain(extra.into_iter().filter(|&line| line > from && line < to))
        .collect();

      lines.sort_by(f64::total_cmp);
      lines.dedup_by(|later, earlier| *later - *earlier < SAME_LINE);
      lines
    };
    // The line a walker follows through each doorway of the storey: the middle of the
    // doorway, across the wall it is in.
    let (mut door_xs, mut door_zs) = (Vec::new(), Vec::new());

    for opening in &self.openings {
      if opening.storey == storey
        && opening.is_way_through()
        && let Some(frame) = self.opening_frame(opening)
      {
        if frame.z.x.abs() < frame.z.z.abs() {
          door_xs.push(frame.origin.x);
        } else {
          door_zs.push(frame.origin.z);
        }
      }
    }

    let (xs, zs) = (lines(west, east, door_xs), lines(north, south, door_zs));
    let (columns, rows) = (xs.len(), zs.len());
    let mut room = StandingRoom {
      xs,
      zs,
      columns,
      rows,
      open: Vec::with_capacity(columns * rows),
    };
    let point = |room: &StandingRoom, column: usize, row: usize| (room.xs[column], room.zs[row]);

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
      let floor = self.floor_level(storey);

      for collider in self.floor_colliders(storey) {
        // Only the points in the box round the collider can be within reach of it.
        let (half_x, half_z) = collider.half_extent();
        // What begins above a walker's head is walked under. What begins above its
        // shoulders (a roof's underside coming down to a wall) is met by its head, which
        // is at its middle; everything else by its shoulders, a radius out.
        if collider.base >= floor + WALKER_HEIGHT {
          continue;
        }

        let margin = if collider.base >= floor + WALKER_HEIGHT * SHOULDER_SHARE {
          0.0
        } else {
          WALKER_RADIUS
        };
        let span = |middle: f64, half: f64, lines: &[f64]| {
          let reach = half + margin;

          lines.partition_point(|&line| line < middle - reach)
            ..lines.partition_point(|&line| line <= middle + reach)
        };

        for row in span(collider.z, half_z, &room.zs) {
          for column in span(collider.x, half_x, &room.xs) {
            let (x, z) = point(&room, column, row);

            if collider.blocks(x, z, margin) {
              room.open[row * columns + column] = false;
            }
          }
        }
      }
    }

    room
  }
}
