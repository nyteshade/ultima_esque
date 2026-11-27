//! Dividing a storey into rooms with inside walls.

use super::super::building_plan::BuildingPlan;
use super::super::partition::{Axis, PARTITION_THICKNESS, Partition};
use super::super::room::{Room, RoomUse};

/// Half the thickness of an inside wall, in metres: how far a room's edge stands from
/// the middle line of the wall that bounds it.
pub(in super::super) const HALF_WALL: f64 = PARTITION_THICKNESS / 2.0;

impl BuildingPlan {
  /// Builds an inside wall on `storey` running along `axis` at `at`, from `from` to
  /// `to`, and returns its place in the plan's list, for the doorways cut through it.
  pub(in super::super) fn inside_wall(
    &mut self,
    storey: usize,
    axis: Axis,
    at: f64,
    run: (f64, f64),
  ) -> usize {
    self.partitions.push(Partition {
      storey,
      axis,
      at,
      from: run.0,
      to: run.1,
    });

    self.partitions.len() - 1
  }

  /// Adds a room on `storey` between the wall faces `edges`, as (west, east, north,
  /// south) in metres.
  pub(in super::super) fn room(
    &mut self,
    storey: usize,
    edges: (f64, f64, f64, f64),
    purpose: RoomUse,
  ) {
    self.rooms.push(Room {
      storey,
      west: edges.0,
      east: edges.1,
      north: edges.2,
      south: edges.3,
      purpose,
    });
  }
}
