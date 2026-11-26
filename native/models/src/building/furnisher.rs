//! Standing furniture in a plan, a piece at a time, each only where it leaves the
//! building usable.

use std::f64::consts::{FRAC_PI_2, PI};

use world::rng::Mulberry32;

use crate::furniture::{Piece, Standing};
use crate::math::Vec3;
use crate::model::{Collider, ColliderShape};
use crate::number::{real, whole};

use super::building_plan::BuildingPlan;
use super::furnishing::floor_collider;
use super::opening::{Fill, Opening, WallRef};
use super::placed::Placed;
use super::room::Room;
use super::wall_side::WallSide;

/// How far into a room the space in front of a window is kept clear of anything taller
/// than its sill, in metres: room to stand at it.
const WINDOW_MOUTH: f64 = 0.5;

/// How far two outlines may overlap before a piece counts as standing in a doorway's
/// or a window's mouth, in metres.
const TOUCHING: f64 = 1e-3;

/// Stands furniture in a plan. Every piece that would be in a walker's way is tried
/// against the plan's own checks before it is kept: it must not stand in a wall, a
/// stair, another piece or the mouth of a door or window, and with it in place every
/// spot a walker must reach still has to be reachable. A piece that fails is left out,
/// so a furnished plan can never trap whoever walks in.
pub(super) struct Furnisher {
  /// The plan being furnished.
  pub(super) plan: BuildingPlan,
  /// The world's generator, for the choices that vary from house to house.
  rng: Mulberry32,
}

impl Furnisher {
  /// Starts furnishing `plan`, with choices drawn from `seed`.
  pub(super) fn new(plan: BuildingPlan, seed: u32) -> Self {
    Self {
      plan,
      rng: Mulberry32::new(seed),
    }
  }

  /// True with a chance of `share`, 0–1.
  pub(super) fn chance(&mut self, share: f64) -> bool {
    self.rng.next_f64() < share
  }

  /// One of `choices`, each as likely as the next. `fallback` if there are none.
  pub(super) fn pick<T: Copy>(&mut self, choices: &[T], fallback: T) -> T {
    let at = whole(self.rng.next_f64() * real(choices.len()));

    choices.get(at).copied().unwrap_or(fallback)
  }

  /// The space in front of an opening that must be kept clear, on the side of its wall
  /// `side` looks to (-1 into the building, 1 out of it): the swing of a door, or
  /// standing room at a window.
  fn mouth(&self, opening: &Opening, side: f64) -> Option<Collider> {
    let frame = self.plan.opening_frame(opening)?;
    let (behind, ahead) = self.plan.opening_reach(opening);
    let depth = match &opening.fill {
      Fill::Door(size) => size.leaf_width,
      Fill::Window(_) => WINDOW_MOUTH,
      Fill::Open => opening.width / 2.0,
    };
    let reach = if side < 0.0 { behind } else { ahead } + depth / 2.0;
    let middle = frame.point(Vec3::Z * (side * reach));
    let (base, height) = self.plan.opening_rise(opening);

    Some(Collider {
      x: middle.x,
      z: middle.z,
      turn: frame.z.x.atan2(frame.z.z),
      shape: ColliderShape::Rect {
        half_width: opening.width / 2.0,
        half_depth: depth / 2.0,
      },
      // A window's mouth starts at its sill: a low chest may stand under it.
      base,
      height: height - base,
    })
  }

  /// True when an outline stands in the mouth of a door or a window on its storey.
  fn in_a_mouth(&self, storey: usize, outline: &Collider) -> bool {
    self
      .plan
      .openings
      .iter()
      .filter(|opening| opening.storey == storey)
      .any(|opening| {
        let sides: &[f64] = if matches!(opening.wall, WallRef::Partition(_)) {
          &[-1.0, 1.0]
        } else {
          &[-1.0]
        };

        sides
          .iter()
          .filter_map(|&side| self.mouth(opening, side))
          .any(|mouth| mouth.intrudes(outline, TOUCHING))
      })
  }

  /// Stands a piece with its middle at (`x`, `z`) on `storey`, turned by `turn` radians,
  /// if it fits there. Returns whether it was kept.
  pub(super) fn stand(&mut self, piece: Piece, storey: usize, x: f64, z: f64, turn: f64) -> bool {
    self.stand_lifted(piece, storey, (x, z), turn, 0.0)
  }

  /// Stands a piece `lift` metres above the floor: on a table, on an altar.
  pub(super) fn stand_lifted(
    &mut self,
    piece: Piece,
    storey: usize,
    at: (f64, f64),
    turn: f64,
    lift: f64,
  ) -> bool {
    let extent = piece.extent();
    let placed = Placed {
      piece,
      storey,
      x: at.0,
      z: at.1,
      turn,
      lift,
    };

    self.plan.furniture.push(placed);

    let kept = match extent.standing {
      Standing::Flat | Standing::Top => true,
      Standing::Wall => {
        // Nothing hangs across a window or a door.
        let floor = self.plan.floor_level(storey);
        let outline = Collider::rect(
          0.0,
          0.0,
          extent.half_width,
          extent.half_depth,
          extent.height,
        )
        .placed(turn, Vec3::new(at.0, floor, at.1));

        !self.in_a_mouth(storey, &outline)
      }
      Standing::Floor => {
        let last = self.plan.furniture.len() - 1;

        !self.plan.piece_collides(last)
          && floor_collider(&self.plan, &placed)
            .is_some_and(|outline| !self.in_a_mouth(storey, &outline))
          && self.plan.walk_faults(storey).is_empty()
      }
    };

    if !kept {
      self.plan.furniture.pop();
    }

    kept
  }

  /// Stands a piece with its back against one wall of a room, its middle at `along`
  /// (its x along the north and south walls, its z along the east and west ones).
  pub(super) fn against(&mut self, piece: Piece, room: &Room, wall: WallSide, along: f64) -> bool {
    let back = piece.extent().half_depth;
    let (x, z, turn) = match wall {
      WallSide::North => (along, room.north + back, 0.0),
      WallSide::South => (along, room.south - back, PI),
      WallSide::West => (room.west + back, along, FRAC_PI_2),
      WallSide::East => (room.east - back, along, -FRAC_PI_2),
    };

    self.stand(piece, room.storey, x, z, turn)
  }

  /// Stands a piece against the first of `places` (a wall and a place along it) where it
  /// fits. Returns whether it was kept anywhere.
  pub(super) fn first_fit(
    &mut self,
    piece: Piece,
    room: &Room,
    places: &[(WallSide, f64)],
  ) -> bool {
    places
      .iter()
      .any(|&(wall, along)| self.against(piece, room, wall, along))
  }

  /// The furnished plan.
  pub(super) fn finish(self) -> BuildingPlan {
    self.plan
  }
}
