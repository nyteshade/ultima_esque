//! A manger with a hay rack over it, on a stable wall.

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::number::{real, whole};
use crate::shape::lump;

use super::super::extent::Extent;
use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, straw, wood};
use super::super::piece::Piece;

/// Width of a rack, in metres: a stall's width less its posts, five feet.
const WIDTH: f64 = 1.5;

/// How far the manger stands out from the wall, in metres.
const DEPTH: f64 = 0.5;

/// Height of the manger's rim, in metres: 1.05, a horse's chest.
const MANGER_RIM: f64 = 1.05;

/// Depth of the manger's box, in metres.
const MANGER: f64 = 0.3;

/// Thickness of the manger's boards, in metres.
const BOARD: f64 = 0.035;

/// Height of the foot and of the top of the rack, in metres: hay is pulled down from
/// above the horse's eye.
const RACK: (f64, f64) = (1.3, 1.95);

/// How far the foot of the rack stands off the wall, in metres.
const RACK_FOOT_OFF: f64 = 0.1;

/// Radius of the rack's two rails, in metres.
const RAIL: f64 = 0.03;

/// Radius of a stave of the rack, in metres: inch ash rods.
const STAVE: f64 = 0.013;

/// How far apart the rack's staves are, in metres: four inches, a muzzle's width.
const STAVE_PITCH: f64 = 0.1;

/// Sides of a rail and a stave up close.
const SIDES: usize = 8;

/// Side of the two legs that carry the manger's front, in metres.
const LEG: f64 = 0.08;

/// How many times the hay's lump is cut finer, up close.
const HAY_CUTS: u32 = 2;

/// How lumpy the hay is, as a share of its size.
const HAY_LUMPS: f64 = 0.25;

/// The seed of the hay's shape. Any fixed number serves.
const SEED: u32 = 0x68_6179;

/// The room a manger and its rack take.
pub(in crate::furniture) fn hay_rack_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, RACK.1 + RAIL)
}

/// A manger on the wall to the north with a rack over it: a boarded trough on two
/// legs, and above it a rack of staves leaning out from the wall, full of hay.
pub(in crate::furniture) fn hay_rack(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let wall = -DEPTH / 2.0;
  let front = DEPTH / 2.0;
  let floor = MANGER_RIM - MANGER;

  // The manger: a floor, a front, a back and two ends.
  kit.worn(&wood(), [WIDTH, BOARD, DEPTH], Vec3::Y * floor);

  for z in [wall + BOARD / 2.0, front - BOARD / 2.0] {
    kit.worn(
      &wood(),
      [WIDTH, MANGER - BOARD, BOARD],
      Vec3::new(0.0, floor + BOARD, z),
    );
  }

  for side in [-1.0, 1.0] {
    kit.worn(
      &wood(),
      [BOARD, MANGER - BOARD, DEPTH - BOARD * 2.0],
      Vec3::new(side * (WIDTH - BOARD) / 2.0, floor + BOARD, 0.0),
    );
    kit.worn(
      &dark_wood(),
      [LEG, floor, LEG],
      Vec3::new(side * (WIDTH - LEG) / 2.0, 0.0, front - LEG / 2.0),
    );
  }

  // The rack: a rail at the wall low down, a rail out over the manger high up, and
  // staves between them.
  let low = Vec3::new(0.0, RACK.0, wall + RACK_FOOT_OFF);
  let high = Vec3::new(0.0, RACK.1, front - RAIL);
  let half = Vec3::X * (WIDTH / 2.0);

  for rail in [low, high] {
    kit.bar(&dark_wood(), rail - half, rail + half, RAIL, SIDES);
  }

  // Every stave up close; farther off fewer and wider, covering the same.
  let (staves, wider) = kit.thinned(whole(WIDTH / STAVE_PITCH), STAVE_PITCH);
  let pitch = STAVE_PITCH * wider;

  for stave in 0..staves {
    let x = Vec3::X * (pitch * (real(stave) - real(staves - 1) / 2.0));

    if wider > 1.0 {
      // Several staves as one slat: as wide as they are together and no thicker than
      // one, so the rack is no deeper seen from its end.
      let up = (high - low).unit_or(Vec3::Y);
      let leaning = Frame {
        x: Vec3::X,
        y: up,
        z: Vec3::X.cross(up),
        origin: low + x,
      };

      kit.within(&leaning, |kit| {
        kit.block(
          &wood(),
          [STAVE * 2.0 * wider, (high - low).length(), STAVE * 2.0],
          Vec3::ZERO,
        );
      });
    } else {
      kit.bar(&wood(), low + x, high + x, STAVE, SIDES);
    }
  }

  // Hay in the rack and a little in the manger.
  let hay = |kit: &mut Kit, low: Vec3, high: Vec3, seed: u32| {
    let shape = lump(1.0, kit.detail.cuts(HAY_CUTS), HAY_LUMPS, seed);

    kit.solid(fitted(shape, low, high), &straw(), Shading::Round);
  };

  hay(
    kit,
    Vec3::new(-WIDTH / 2.0 + RAIL, RACK.0, wall),
    Vec3::new(
      WIDTH / 2.0 - RAIL,
      RACK.1 + RAIL,
      wall + (DEPTH - RAIL * 2.0) * HAY_FILLS,
    ),
    SEED,
  );
  hay(
    kit,
    Vec3::new(-WIDTH / 2.0 + BOARD, floor + BOARD, wall + BOARD),
    Vec3::new(WIDTH / 2.0 - BOARD, MANGER_RIM + BOARD, front - BOARD),
    SEED + 1,
  );

  // Strands pulled half out between the staves, hanging where muzzles have left them.
  let mut rng = world::rng::Mulberry32::new(SEED);

  for _ in 0..kit.detail.count(STRANDS) {
    let share = rng.next_f64();
    let root = low.lerp(high, share) + Vec3::X * ((rng.next_f64() - 0.5) * (WIDTH - RAIL * 4.0));
    let hang = STRAND.1 * (0.5 + rng.next_f64() / 2.0);
    let lean = (rng.next_f64() - 0.5) * hang;

    kit.sheet(
      crate::shape::quad_sheet(
        root - Vec3::X * (STRAND.0 / 2.0),
        Vec3::X * STRAND.0,
        Vec3::new(lean, -hang, STAVE * 2.0),
      ),
      &straw(),
      Shading::Flat,
    );
  }
}

/// How many strands of hay hang out through the rack, up close.
const STRANDS: usize = 90;

/// A strand: its width and its greatest length, in metres. A wisp of several stalks.
const STRAND: (f64, f64) = (0.012, 0.22);

/// How far out from the wall the hay in the rack reaches, as a share of the rack's
/// own reach: the rack leans, so the hay lies behind its staves.
const HAY_FILLS: f64 = 0.62;
