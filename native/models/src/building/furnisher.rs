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
use super::plan_check::LEAST_REACH;
use super::room::Room;
use super::standing_room::WALKER_RADIUS;
use super::wall_side::WallSide;
use super::waypoints::ENTRY_INSET;

/// How far into a room the space in front of a window is kept clear of anything taller
/// than its sill, in metres: room to stand at it.
const WINDOW_MOUTH: f64 = 0.5;

/// (A doorway is kept clear for the swing of its leaf or a pace in, whichever is more,
/// and a walker's own radius beyond that: whoever comes through can stand clear of it.)
///
/// How far two outlines may overlap before a piece counts as standing in a doorway's
/// or a window's mouth, in metres.
const TOUCHING: f64 = 1e-3;

/// The height above which a piece of furniture hides the wall behind it, in metres:
/// nothing is hung behind a cupboard, but a sconce burns over a chest.
const HIDES_THE_WALL: f64 = 1.3;

/// How much deeper than a pace and a walker's radius a doorway's mouth is kept clear,
/// in metres: one step of the grid a floor is walked on, so the rounding of a walker's
/// place to that grid never finds the way in shut.
const MOUTH_MARGIN: f64 = 0.1;

/// How far beyond a walker's own radius the places a walker must stand are kept clear
/// of furniture, in metres: one step of the grid a floor is walked on.
const LANDING_MARGIN: f64 = 0.1;

/// How far to each side of a doorway its mouth is kept clear, in metres: what the
/// corner of a square thing turned on the skew reaches past its own side (0.35 m of a
/// barrel's half width times the root of two, less the half width), and a little.
const BESIDE_A_DOOR: f64 = 0.2;

/// Spacing of the points a room's floor is tried at to see how much of it can still be
/// walked to, in metres: every other point of the floor's own grid.
const ROOM_SAMPLE: f64 = 0.2;

/// One more than the greatest number a plan's own roll may be: any range a few times
/// the number of choices made from it serves.
const ROLL_RANGE: f64 = 1024.0;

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
  /// A number drawn once from the seed, the same for every room of the plan.
  roll: usize,
}

impl Furnisher {
  /// Starts furnishing `plan`, with choices drawn from `seed`.
  pub(super) fn new(plan: BuildingPlan, seed: u32) -> Self {
    let mut rng = Mulberry32::new(seed);
    let roll = whole(rng.next_f64() * ROLL_RANGE);

    Self { plan, rng, roll }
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
      Fill::Door(size) => size.leaf_width.max(ENTRY_INSET) + WALKER_RADIUS + MOUTH_MARGIN,
      Fill::Window(_) => WINDOW_MOUTH,
      Fill::Open => opening.width / 2.0,
    };
    // Beside a doorway the wall is kept clear too, so nothing's corner stands within a
    // walker's reach of the way through.
    let beside = if matches!(opening.fill, Fill::Window(_)) {
      0.0
    } else {
      BESIDE_A_DOOR
    };
    let reach = if side < 0.0 { behind } else { ahead } + depth / 2.0;
    let middle = frame.point(Vec3::Z * (side * reach));
    let (base, height) = self.plan.opening_rise(opening);

    Some(Collider {
      x: middle.x,
      z: middle.z,
      turn: frame.z.x.atan2(frame.z.z),
      shape: ColliderShape::Rect {
        half_width: opening.width / 2.0 + beside,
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

    let kept = self.under_the_roof(&placed)
      && match extent.standing {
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

          !self.in_a_mouth(storey, &outline) && !self.hangs_over_another(&placed, &outline)
        }
        Standing::Floor => {
          let last = self.plan.furniture.len() - 1;

          !self.plan.piece_collides(last)
            && floor_collider(&self.plan, &placed).is_some_and(|outline| {
              !self.in_a_mouth(storey, &outline) && !self.crowds_a_landing(storey, &outline)
            })
            && self.can_still_be_walked(&placed)
        }
      };

    if !kept {
      self.plan.furniture.pop();
    }

    kept
  }

  /// True when the whole of a placed piece, from its foot to its top, stays under the
  /// roof's slope over its storey: in a garret, a cupboard or a sconce against an eaves
  /// wall lower than itself would show through the roof.
  fn under_the_roof(&self, placed: &Placed) -> bool {
    let extent = placed.piece.extent();
    let outline = Collider::rect(0.0, 0.0, extent.half_width, extent.half_depth, 0.0)
      .placed(placed.turn, Vec3::new(placed.x, 0.0, placed.z));
    let (half_x, half_z) = outline.half_extent();
    let top = placed.lift + extent.height;

    [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
      .into_iter()
      .all(|(east, south)| {
        self
          .plan
          .roof_over(
            placed.storey,
            outline.x + east * half_x,
            outline.z + south * half_z,
          )
          .is_none_or(|roof| top <= roof)
      })
  }

  /// True when an outline stands within a walker's reach, and a margin, of a place a
  /// walker must stand on its storey: where they arrive, the foot and the head of a
  /// stair, either side of an inside door. The floor's grid alone lets a piece stand
  /// exactly a walker's radius from such a place; whoever steps there off a stair
  /// would brush it.
  fn crowds_a_landing(&self, storey: usize, outline: &Collider) -> bool {
    self
      .plan
      .waypoints(storey)
      .iter()
      .any(|&(x, z)| outline.blocks(x, z, WALKER_RADIUS + LANDING_MARGIN))
  }

  /// True when, with `placed` standing, its storey can still be used: every place a
  /// walker must stand at is reached from where they arrive, at least [`LEAST_REACH`]
  /// of the storey's open floor is reached, and so is at least that share of the open
  /// floor of the room the piece stands in. The last keeps one crowded room from using
  /// up the whole storey's allowance and one piece from shutting off the end of a room.
  fn can_still_be_walked(&self, placed: &Placed) -> bool {
    let points = self.plan.waypoints(placed.storey);
    let Some(&(x, z)) = points.first() else {
      return true;
    };
    let floor = self.plan.standing_room(placed.storey);
    let walk = floor.walk_from(x, z);

    if walk.share < LEAST_REACH || points.iter().any(|&(x, z)| !walk.reaches(x, z)) {
      return false;
    }

    let Some(room) = self
      .plan
      .rooms
      .iter()
      .find(|room| room.storey == placed.storey && room.holds(placed.x, placed.z))
    else {
      return true;
    };
    let (mut open, mut reached) = (0, 0);
    let mut x = room.west + ROOM_SAMPLE / 2.0;

    while x < room.east {
      let mut z = room.north + ROOM_SAMPLE / 2.0;

      while z < room.south {
        if !floor.blocked(x, z) {
          open += 1;

          if walk.reaches(x, z) {
            reached += 1;
          }
        }

        z += ROOM_SAMPLE;
      }

      x += ROOM_SAMPLE;
    }

    real(reached) >= real(open) * LEAST_REACH
  }

  /// True when a thing to be hung on a wall would hang across another thing hung there,
  /// or behind a piece of furniture tall enough to hide it.
  fn hangs_over_another(&self, hung: &Placed, outline: &Collider) -> bool {
    let floor = self.plan.floor_level(hung.storey);

    self
      .plan
      .furniture
      .iter()
      .filter(|other| other.storey == hung.storey && *other != hung)
      .any(|other| {
        let extent = other.piece.extent();
        let in_the_way = match extent.standing {
          Standing::Wall => true,
          Standing::Floor => extent.height > HIDES_THE_WALL,
          Standing::Flat | Standing::Top => false,
        };

        in_the_way
          && Collider::rect(
            0.0,
            0.0,
            extent.half_width,
            extent.half_depth,
            extent.height,
          )
          .placed(other.turn, Vec3::new(other.x, floor, other.z))
          .overlaps(outline, TOUCHING)
      })
  }

  /// A whole number drawn once per plan from its generator's seed, for choices every
  /// room of the plan must agree on.
  pub(super) fn trade_roll(&self) -> usize {
    self.roll
  }

  /// The pieces in another order, drawn from the plan's generator: what stands where
  /// along a wall differs from house to house.
  pub(super) fn shuffled(&mut self, pieces: &[Piece]) -> Vec<Piece> {
    let mut pieces = pieces.to_vec();

    for at in (1..pieces.len()).rev() {
      let other = whole(self.rng.next_f64() * real(at + 1)).min(at);

      pieces.swap(at, other);
    }

    pieces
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
