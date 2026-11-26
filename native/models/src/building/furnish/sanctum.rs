//! A chapel's sanctum.

use std::f64::consts::TAU;

use crate::furniture::Piece;
use crate::number::real;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::CHAPEL_TEAL;

/// How many pillars ring the altar. Same value as in
/// `renderer/interiors/rooms/sanctum.js`.
const PILLARS: usize = 6;

/// Radius of the ring of pillars, as a share of the room's lesser side: the browser
/// version's 3.6 m in an 11 m room.
const RING_SHARE: f64 = 0.33;

/// Radius of each pillar, in metres. Same value as in sanctum.js.
const PILLAR_RADIUS: f64 = 0.3;

/// How far north of the room's middle the altar stands, in metres. Same value as in
/// sanctum.js.
const ALTAR_NORTH: f64 = 0.6;

/// Size of the rug that leads to the altar, in metres. Same value as in sanctum.js.
const RUG: (f64, f64) = (2.2, 3.6);

/// Height of an altar's top, where its candles stand, in metres. Same value as the
/// altar's block in `renderer/interiors/furniture/altar.js`.
const ALTAR_TOP: f64 = 1.0;

/// How far from the altar's middle each candle stands, in metres. Same value as in
/// sanctum.js.
const CANDLE_ASIDE: f64 = 0.6;

impl Furnisher {
  /// A sanctum: the altar a little north of the middle inside a ring of six pillars, a
  /// rug leading to it from the door, candles on it, sconces on the walls. The ring
  /// starts due east of the altar, so its gaps face north and south and the way from
  /// the door to the altar runs between two pillars, never into one.
  pub(super) fn sanctum(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let altar_z = middle_z - ALTAR_NORTH;
    let ring = room.width().min(room.depth()) * RING_SHARE;
    let pillar = Piece::Pillar {
      height: self.plan.headroom(storey),
      radius: PILLAR_RADIUS,
    };

    self.stand(Piece::Altar, storey, middle_x, altar_z, 0.0);

    for at in 0..PILLARS {
      // Angles are measured from the east, so the first pillar is due east of the altar
      // and none stands due south, toward the door.
      let angle = TAU * real(at) / real(PILLARS);

      self.stand(
        pillar,
        storey,
        middle_x + ring * angle.cos(),
        altar_z + ring * angle.sin(),
        0.0,
      );
    }

    self.stand(
      Piece::Rug {
        width: RUG.0,
        depth: RUG.1,
        color: CHAPEL_TEAL,
      },
      storey,
      middle_x,
      altar_z + ring,
      0.0,
    );

    for side in [-1.0, 1.0] {
      self.stand_lifted(
        Piece::Candle,
        storey,
        (middle_x + side * CANDLE_ASIDE, altar_z),
        0.0,
        ALTAR_TOP,
      );
      self.against(
        Piece::Sconce { lit: true },
        room,
        WallSide::North,
        middle_x + side * ring,
      );
    }

    self.against(
      Piece::Sconce { lit: false },
      room,
      WallSide::West,
      middle_z + 2.0,
    );
    self.against(
      Piece::Sconce { lit: false },
      room,
      WallSide::East,
      middle_z + 2.0,
    );
  }
}
