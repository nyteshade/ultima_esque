//! The checks that hold a plan to being buildable and usable.

use std::f64::consts::TAU;

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::furnishing::floor_collider;
use super::opening::{Fill, Opening, WallRef};
use super::plan_fault::PlanFault;

/// The least masonry left between two openings, and between an opening and the end of
/// its wall, in metres: 0.2, a pier one stone wide. Less and there is nothing to carry
/// the lintels.
pub const LEAST_PIER: f64 = 0.2;

/// The least wall left above an opening's head, in metres: the depth of its lintel.
pub const LINTEL_DEPTH: f64 = 0.15;

/// How far two things may overlap before it counts as a collision, in metres: a
/// millimetre, so pieces that touch a wall or each other pass.
const TOUCHING: f64 = 1e-3;

/// The least share of a floor's open points that must be reachable from where a walker
/// arrives on it. The owner's rule is "over 90%"; furniture is only ever placed while
/// this holds.
pub const LEAST_REACH: f64 = 0.9;

/// How far a size may differ from what was asked before it counts as wrong, in metres.
const SAME_SIZE: f64 = 1e-9;

impl BuildingPlan {
  /// The ends of the stretch of wall an opening may be cut in, along the wall, or `None`
  /// if the plan has no such wall. A round wall has no ends.
  fn wall_run(&self, opening: &Opening) -> Option<(f64, f64)> {
    match (opening.wall, self.footprint) {
      (WallRef::Outer(side), Footprint::Rect { width, depth }) => {
        let half = if side.runs_along_x() { width } else { depth } / 2.0 - self.wall_thickness;

        Some((-half, half))
      }
      (WallRef::Round, Footprint::Round { .. }) => Some((f64::NEG_INFINITY, f64::INFINITY)),
      (WallRef::Partition(at), _) => {
        let partition = self.partitions.get(at)?;

        (partition.storey == opening.storey).then_some((partition.from, partition.to))
      }
      _ => None,
    }
  }

  /// The span an opening takes up along its wall with half a pier added each side, in
  /// the wall's own measure: metres, or radians round a tower.
  fn padded_span(&self, opening: &Opening) -> (f64, f64) {
    if opening.wall == WallRef::Round {
      let inside =
        (self.storey_radius(opening.storey) - self.wall_thickness).max(f64::MIN_POSITIVE);
      let half = self.half_angle(opening) + LEAST_PIER / 2.0 / inside;

      (opening.along - half, opening.along + half)
    } else {
      let (from, to) = opening.span();

      (from - LEAST_PIER / 2.0, to + LEAST_PIER / 2.0)
    }
  }

  /// Everything wrong with the openings: walls that do not exist, openings past a wall's
  /// end or too tall for their storey, openings that overlap, doorways the wrong size.
  pub(super) fn opening_faults(&self, faults: &mut Vec<PlanFault>) {
    for (at, opening) in self.openings.iter().enumerate() {
      let Some((from, to)) = self.wall_run(opening) else {
        faults.push(PlanFault::NoSuchWall { opening: at });

        continue;
      };
      let (start, end) = opening.span();
      let room = self.headroom(opening.storey) - LINTEL_DEPTH;

      if start < from + LEAST_PIER || end > to - LEAST_PIER {
        faults.push(PlanFault::PastWallEnd { opening: at });
      }

      if opening.sill < 0.0 || opening.sill + opening.height > room {
        faults.push(PlanFault::TooTall { opening: at });
      }

      if let Fill::Door(size) = &opening.fill
        && ((size.opening_width() - opening.width).abs() > SAME_SIZE
          || (size.opening_height() - opening.height).abs() > SAME_SIZE
          || opening.sill != 0.0)
      {
        faults.push(PlanFault::DoorDoesNotFit { opening: at });
      }

      for (other_at, other) in self.openings.iter().enumerate().skip(at + 1) {
        let (low, high) = self.opening_rise(opening);
        let (other_low, other_high) = self.opening_rise(other);
        let (a, b) = self.padded_span(opening);
        let (c, d) = self.padded_span(other);
        // Round a tower the same opening comes round again every turn.
        let turns: &[f64] = if opening.wall == WallRef::Round {
          &[-TAU, 0.0, TAU]
        } else {
          &[0.0]
        };

        if other.wall == opening.wall
          && low < other_high
          && other_low < high
          && turns.iter().any(|turn| a < d + turn && c + turn < b)
        {
          faults.push(PlanFault::Overlap {
            first: at,
            second: other_at,
          });
        }
      }
    }
  }

  /// Everything wrong with how one storey can be walked: something solid at a place a
  /// walker must stand, or too little of the floor reachable from where they arrive.
  pub(super) fn walk_faults(&self, storey: usize) -> Vec<PlanFault> {
    let mut faults = Vec::new();
    let points = self.waypoints(storey);
    let Some(&(x, z)) = points.first() else {
      return faults;
    };
    let room = self.standing_room(storey);
    let walk = room.walk_from(x, z);

    for &at in &points {
      if !walk.reaches(at.0, at.1) {
        faults.push(PlanFault::WaypointBlocked { storey, at });
      }
    }

    if walk.share < LEAST_REACH {
      faults.push(PlanFault::FloorCutOff {
        storey,
        share: walk.share,
      });
    }

    faults
  }

  /// True when the piece of furniture at `at` stands in a wall, a stair or another
  /// piece, or outside the walls.
  pub(super) fn piece_collides(&self, at: usize) -> bool {
    let Some(placed) = self.furniture.get(at) else {
      return false;
    };
    let Some(own) = floor_collider(self, placed) else {
      return false;
    };
    let fixed = self.fixed_colliders(placed.storey).into_iter();
    let others = self
      .furniture
      .iter()
      .enumerate()
      .filter(|(other, piece)| *other != at && piece.storey == placed.storey)
      .filter_map(|(_, piece)| floor_collider(self, piece));
    let (west, east, north, south) = self.interior(placed.storey);
    let (half_x, half_z) = own.half_extent();
    let outside = own.x - half_x < west - TOUCHING
      || own.x + half_x > east + TOUCHING
      || own.z - half_z < north - TOUCHING
      || own.z + half_z > south + TOUCHING;

    outside
      || fixed
        .chain(others)
        .any(|other| own.intrudes(&other, TOUCHING))
  }

  /// Everything wrong with the plan. Empty for a plan that can be built and used: every
  /// opening inside its wall and clear of the others, every door the size of its
  /// doorway, every room inside the walls, no furniture in a wall or in another piece,
  /// a way in, and on every storey nothing solid where a walker arrives and at least
  /// [`LEAST_REACH`] of the open floor reachable from there.
  #[must_use]
  pub fn faults(&self) -> Vec<PlanFault> {
    let mut faults = Vec::new();

    self.opening_faults(&mut faults);

    for (at, room) in self.rooms.iter().enumerate() {
      let (west, east, north, south) = self.interior(room.storey);

      if room.west < west - SAME_SIZE
        || room.east > east + SAME_SIZE
        || room.north < north - SAME_SIZE
        || room.south > south + SAME_SIZE
        || room.storey >= self.storeys.len()
      {
        faults.push(PlanFault::RoomOutside { room: at });
      }
    }

    for at in 0..self.furniture.len() {
      if self.piece_collides(at) {
        faults.push(PlanFault::FurnitureCollides { piece: at });
      }
    }

    if self.entrances().next().is_none() {
      faults.push(PlanFault::NoEntrance);
    }

    for storey in 0..self.storeys.len() {
      faults.extend(self.walk_faults(storey));
    }

    faults
  }
}
