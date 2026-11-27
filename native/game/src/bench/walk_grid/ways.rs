//! The ways a walker finds between two places of a town.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::walk_grid::{NEIGHBOURS, STEP_METERS, WalkGrid};

impl WalkGrid {
  /// The way over open places from one to another, both ends in it, by steps to any of
  /// the eight neighbours, that keeps most room round it: each step counts for more the
  /// nearer it passes to something closed, as `1 + arrival / room`, so the way keeps to the
  /// middle of the street where the bench's walker, cutting each corner by its arrival
  /// distance, has room to cut it. `None` when no way joins them.
  pub(crate) fn path(
    &self,
    from: (usize, usize),
    to: (usize, usize),
  ) -> Option<Vec<(usize, usize)>> {
    /// Costs are kept as whole micrometers, so the heap orders them exactly.
    const MICROMETERS: f64 = 1_000_000.0;

    let index = |(column, row): (usize, usize)| row * self.size.0 + column;
    let mut came_from: Vec<Option<(usize, usize)>> = vec![None; self.open.len()];
    let mut cost = vec![u64::MAX; self.open.len()];
    let mut queue = BinaryHeap::from([Reverse((0_u64, from))]);

    *came_from.get_mut(index(from))? = Some(from);
    *cost.get_mut(index(from))? = 0;

    while let Some(Reverse((spent, at))) = queue.pop() {
      if at == to {
        let mut path = vec![to];
        let mut step = to;

        while step != from {
          step = (*came_from.get(index(step))?)?;
          path.push(step);
        }

        path.reverse();

        return Some(path);
      }

      if spent > *cost.get(index(at))? {
        continue;
      }

      for (dx, dz) in NEIGHBOURS {
        // A step off the grid's edge leads nowhere.
        let Some(next) = at.0.checked_add_signed(dx).zip(at.1.checked_add_signed(dz)) else {
          continue;
        };

        if !self.is_open(next) {
          continue;
        }

        let length = if dx != 0 && dz != 0 {
          STEP_METERS * std::f64::consts::SQRT_2
        } else {
          STEP_METERS
        };
        let room = self
          .room
          .get(index(next))
          .copied()
          .unwrap_or(0.0)
          .max(STEP_METERS);
        #[expect(
          clippy::cast_possible_truncation,
          clippy::cast_sign_loss,
          reason = "a step's cost, a few meters, in micrometers"
        )]
        let step = (length * (1.0 + self.arrival / room) * MICROMETERS).round() as u64;
        let total = spent.saturating_add(step);

        if total < *cost.get(index(next))? {
          cost[index(next)] = total;
          came_from[index(next)] = Some(at);
          queue.push(Reverse((total, next)));
        }
      }
    }

    None
  }

  /// Whether the straight line between two places crosses only open places, looked at
  /// every half step along it.
  fn clear(&self, from: (usize, usize), to: (usize, usize), room: f64) -> bool {
    self.clear_between(self.place(from), self.place(to), room)
  }

  /// Whether the straight line between two points, in meters, crosses only open places
  /// with at least `room` meters round them.
  fn clear_between(&self, a: (f64, f64), b: (f64, f64), room: f64) -> bool {
    let length = (b.0 - a.0).hypot(b.1 - a.1);
    // Half a step apart: no place is jumped over.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a town's width over a quarter meter"
    )]
    let looks = (length / (STEP_METERS / 2.0)).ceil() as usize;

    (0..=looks).all(|look| {
      #[expect(clippy::cast_precision_loss, reason = "a few hundred looks")]
      let share = look as f64 / looks.max(1) as f64;
      let (x, z) = (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
      #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a point inside the grid, a few hundred places a side"
      )]
      let at = (
        ((x - self.corner.0) / STEP_METERS).floor().max(0.0) as usize,
        ((z - self.corner.1) / STEP_METERS).floor().max(0.0) as usize,
      );

      self.is_open(at)
        && self
          .room
          .get(at.1 * self.size.0 + at.0)
          .is_some_and(|here| *here >= room)
    })
  }

  /// The fewest places of `path` that keep each straight stretch between two of them
  /// clear: from each kept place, on to the furthest place a clear line reaches, from the
  /// place itself and from where the walker turns for it, its arrival distance short of it
  /// on the stretch before, so that cutting the corner cuts through nothing.
  pub(crate) fn straightened(&self, path: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut kept: Vec<usize> = Vec::new();
    let mut at = 0;

    if !path.is_empty() {
      kept.push(0);
    }

    while at + 1 < path.len() {
      let turned_at = kept
        .len()
        .checked_sub(2)
        .and_then(|before| kept.get(before))
        .map_or(self.place(path[at]), |before| {
          let (a, b) = (self.place(path[*before]), self.place(path[at]));
          let length = (b.0 - a.0).hypot(b.1 - a.1);
          let back = (self.arrival / length.max(STEP_METERS)).min(1.0);

          (b.0 + (a.0 - b.0) * back, b.1 + (a.1 - b.1) * back)
        });
      // A stretch keeps the room it is asked for, or as much as the way it stands for has
      // at its narrowest.
      let room_of = |next: usize| {
        path
          .get(at..=next)
          .unwrap_or_default()
          .iter()
          .map(|place| self.room[place.1 * self.size.0 + place.0])
          .fold(self.least_room, f64::min)
      };
      let reach = (at + 1..path.len())
        .rev()
        .find(|next| {
          let room = room_of(*next);

          self.clear(path[at], path[*next], room)
            && self.clear_between(turned_at, self.place(path[*next]), room)
        })
        .unwrap_or(at + 1);

      kept.push(reach);
      at = reach;
    }

    kept.into_iter().map(|at| path[at]).collect()
  }
}
