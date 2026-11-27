//! Arranging pieces in a room: rows along walls, things on things, things before things.

use crate::furniture::{Piece, Standing};

use super::super::furnisher::Furnisher;
use super::super::placed::Placed;
use super::super::room::Room;
use super::super::wall_side::WallSide;

/// The gap left between neighbours in a row along a wall, in metres: a hand's breadth,
/// so two things can each be moved.
const BESIDE: f64 = 0.08;

/// How far along a wall a piece is moved on between tries, in metres, when it does not
/// fit where it was first put: past a door's swing or a window in a few tries.
const SHIFT: f64 = 0.25;

/// How far from a room's corner a row along a wall starts, in metres.
const FROM_CORNER: f64 = 0.06;

/// How far a rug's edge keeps from the walls, in metres.
const RUG_FROM_WALL: f64 = 0.1;

impl Furnisher {
  /// True when the room is as full as it is furnished to: a little over the middle of
  /// what rooms of its use have.
  pub(super) fn full(&self, room: &Room) -> bool {
    let (least, most) = room.purpose.furnished_share();

    self.plan.furnished_share(room) >= least + (most - least) * FULLNESS
  }

  /// The two ends of one wall of a room along its run, a little in from the corners:
  /// west to east for the north wall, and on round the room clockwise seen from above.
  pub(super) fn wall_span(room: &Room, wall: WallSide) -> (f64, f64) {
    match wall {
      WallSide::North => (room.west + FROM_CORNER, room.east - FROM_CORNER),
      WallSide::East => (room.north + FROM_CORNER, room.south - FROM_CORNER),
      WallSide::South => (room.east - FROM_CORNER, room.west + FROM_CORNER),
      WallSide::West => (room.south - FROM_CORNER, room.north + FROM_CORNER),
    }
  }

  /// Stands `pieces` side by side with their backs to one wall of a room, in order from
  /// `span.0` toward `span.1` along it, each as near the last as it fits: past a
  /// doorway, under a window if it is low enough. Stops when the room is as full as
  /// such rooms are. Returns the pieces that found no place.
  pub(super) fn row(
    &mut self,
    room: &Room,
    wall: WallSide,
    span: (f64, f64),
    pieces: &[Piece],
  ) -> Vec<Piece> {
    let sign = if span.1 >= span.0 { 1.0 } else { -1.0 };
    let mut cursor = span.0;
    let mut left: Vec<Piece> = pieces.to_vec();
    let mut at = 0;

    while at < left.len() {
      let Some(&piece) = left.get(at) else {
        break;
      };
      let extent = piece.extent();
      let counts = extent.standing == Standing::Floor;
      let half = extent.half_width;
      let mut along = cursor + sign * half;
      let mut stood = false;

      if counts && self.full(room) {
        break;
      }

      while (span.1 - (along + sign * half)) * sign >= 0.0 {
        if self.against(piece, room, wall, along) {
          cursor = along + sign * (half + BESIDE);
          stood = true;

          break;
        }

        along += sign * SHIFT;
      }

      if stood {
        left.remove(at);
        at = 0;
      } else {
        // What does not fit on this wall is passed over, for the next wall to try.
        at += 1;
      }
    }

    left
  }

  /// Stands `pieces` round the walls of a room, a row along each wall in turn starting
  /// with `first`, until they are all placed, the walls are used up or the room is as
  /// full as such rooms are.
  pub(super) fn round_walls(&mut self, room: &Room, first: WallSide, pieces: &[Piece]) {
    let mut left = pieces.to_vec();
    let start = WallSide::ALL
      .iter()
      .position(|&wall| wall == first)
      .unwrap_or(0);

    for turn in 0..WallSide::ALL.len() {
      let Some(&wall) = WallSide::ALL.get((start + turn) % WallSide::ALL.len()) else {
        continue;
      };

      left = self.row(room, wall, Self::wall_span(room, wall), &left);
    }
  }

  /// Stands a piece a room cannot do without against the first stretch of any wall
  /// where it fits, however full the room is, trying the walls from `first` round.
  /// Returns whether it stood.
  pub(super) fn must_have(&mut self, room: &Room, first: WallSide, piece: Piece) -> bool {
    let start = WallSide::ALL
      .iter()
      .position(|&wall| wall == first)
      .unwrap_or(0);
    let half = piece.extent().half_width;

    (0..WallSide::ALL.len()).any(|turn| {
      let Some(&wall) = WallSide::ALL.get((start + turn) % WallSide::ALL.len()) else {
        return false;
      };
      let (from, to) = Self::wall_span(room, wall);
      let sign = (to - from).signum();
      let mut along = from + sign * half;

      while (to - (along + sign * half)) * sign >= 0.0 {
        if self.against(piece, room, wall, along) {
          return true;
        }

        along += sign * SHIFT;
      }

      false
    })
  }

  /// The piece stood last.
  pub(super) fn last(&self) -> Option<Placed> {
    self.plan.furniture.last().copied()
  }

  /// Stands a piece on top of `base`, `aside` metres from its middle along its own
  /// width and depth. Returns whether it was kept.
  pub(super) fn on(&mut self, base: &Placed, piece: Piece, aside: (f64, f64)) -> bool {
    self.on_at(base, piece, aside, base.piece.extent().height)
  }

  /// Stands a piece on `base` at `top` metres above the floor `base` stands on: on an
  /// altar's table, under the crystal that makes it taller.
  pub(super) fn on_at(&mut self, base: &Placed, piece: Piece, aside: (f64, f64), top: f64) -> bool {
    let (sin, cos) = base.turn.sin_cos();
    let at = (
      base.x + aside.0 * cos + aside.1 * sin,
      base.z - aside.0 * sin + aside.1 * cos,
    );

    self.stand_lifted(piece, base.storey, at, base.turn, base.lift + top)
  }

  /// The point `out` metres into a room from one of its walls, at `along` on that wall.
  pub(super) fn before(room: &Room, wall: WallSide, along: f64, out: f64) -> (f64, f64) {
    match wall {
      WallSide::North => (along, room.north + out),
      WallSide::South => (along, room.south - out),
      WallSide::West => (room.west + out, along),
      WallSide::East => (room.east - out, along),
    }
  }

  /// Stands a piece at a point, its front turned the way `toward` faces.
  pub(super) fn facing(
    &mut self,
    piece: Piece,
    storey: usize,
    at: (f64, f64),
    toward: WallSide,
  ) -> bool {
    self.stand(piece, storey, at.0, at.1, toward.facing())
  }

  /// Lays a rug `size` metres (along x, along z) on a room's floor with its middle as
  /// near `at` as keeps the whole of it inside the room, a hand from the walls. A rug
  /// larger than the room is not laid.
  pub(super) fn rug(&mut self, room: &Room, at: (f64, f64), size: (f64, f64), color: [u8; 3]) {
    let (half_x, half_z) = (size.0 / 2.0 + RUG_FROM_WALL, size.1 / 2.0 + RUG_FROM_WALL);

    if room.width() < half_x * 2.0 || room.depth() < half_z * 2.0 {
      return;
    }

    self.stand(
      Piece::Rug {
        width: size.0,
        depth: size.1,
        color,
      },
      room.storey,
      at.0.clamp(room.west + half_x, room.east - half_x),
      at.1.clamp(room.north + half_z, room.south - half_z),
      0.0,
    );
  }

  /// The places in a room a thing that stands free of the walls is tried at, in order:
  /// each of `first`, then the middle of the room, then the quarter points along its
  /// longer side and along its shorter.
  pub(super) fn places(room: &Room, first: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let (x, z) = room.middle();
    let (along_x, along_z) = ((room.width() / 4.0, 0.0), (0.0, room.depth() / 4.0));
    let (long, short) = if room.width() >= room.depth() {
      (along_x, along_z)
    } else {
      (along_z, along_x)
    };
    let mut places = first.to_vec();

    places.extend([
      (x, z),
      (x - long.0, z - long.1),
      (x + long.0, z + long.1),
      (x - short.0, z - short.1),
      (x + short.0, z + short.1),
    ]);
    places
  }

  /// Stands a piece free of the walls at the first of [`Furnisher::places`] where it
  /// fits, turned by `turn` or a quarter turn more. Returns it as it stands.
  pub(super) fn somewhere(
    &mut self,
    room: &Room,
    first: &[(f64, f64)],
    piece: Piece,
    turn: f64,
  ) -> Option<Placed> {
    for place in Self::places(room, first) {
      for way in [turn, turn + std::f64::consts::FRAC_PI_2] {
        if self.stand(piece, room.storey, place.0, place.1, way) {
          return self.last();
        }
      }
    }

    None
  }

  /// Stands a table set (see [`Furnisher::table_set`]) in a room at the first of `at`
  /// where it fits either way round, then at the rest of [`Furnisher::places`]. Returns
  /// where it stood.
  pub(super) fn table_somewhere(
    &mut self,
    room: &Room,
    at: &[(f64, f64)],
    size: (f64, f64),
    lengthwise: bool,
  ) -> Option<(f64, f64)> {
    for place in Self::places(room, at) {
      for way in [lengthwise, !lengthwise] {
        if self.table_set(room.storey, place, size, way) {
          return Some(place);
        }
      }
    }

    None
  }

  /// Hangs lit sconces along the walls of a room, about one to every `spacing` metres
  /// of wall, wherever nothing is in the way.
  pub(super) fn sconces(&mut self, room: &Room, spacing: f64) {
    for wall in WallSide::ALL {
      let (from, to) = Self::wall_span(room, wall);
      let count = crate::number::whole((to - from).abs() / spacing).max(1);

      for at in 0..count {
        let along =
          from + (to - from) * (crate::number::real(at) + 0.5) / crate::number::real(count);

        self.against(Piece::Sconce { lit: at % 2 == 0 }, room, wall, along);
      }
    }
  }
}

/// How far between the least and the most that rooms of a use are furnished a room is
/// filled, 0–1: a little over the middle, since the hearth and the table take a good
/// part of the share before anything stands along the walls.
const FULLNESS: f64 = 0.6;
