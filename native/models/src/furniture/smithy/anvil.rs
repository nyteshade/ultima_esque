//! An anvil on its block.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::{Shading, Surface};
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, pale_wood, steel};

/// Radius of the block, in metres: a butt of elm a foot and a half through.
const BLOCK: f64 = 0.24;

/// Height of the block, in metres: it brings the anvil's face to the smith's knuckles.
const BLOCK_HEIGHT: f64 = 0.52;

/// Sides of the block up close.
const BLOCK_SIDES: usize = 16;

/// Height of the anvil's face above the floor, in metres: 0.8, the knuckles of a
/// hanging fist, where a hammer falls level.
const FACE_HEIGHT: f64 = 0.8;

/// The anvil's foot: its length, height and width, in metres.
const FOOT: [f64; 3] = [0.3, 0.07, 0.2];

/// The anvil's waist: its length and width, in metres.
const WAIST: (f64, f64) = (0.17, 0.11);

/// The anvil's body under its face: its length, height and width, in metres.
const BODY: [f64; 3] = [0.3, 0.1, 0.12];

/// The horn: its length and its radius where it leaves the body, in metres.
const HORN: (f64, f64) = (0.2, 0.05);

/// Sides of the horn up close.
const HORN_SIDES: usize = 12;

/// The heel that overhangs the far end: its length and thickness, in metres.
const HEEL: (f64, f64) = (0.1, 0.045);

/// The hammer left on the block: its head's length, height and width, and its
/// handle's length and radius, in metres. A two-pound cross-peen.
const HAMMER: ([f64; 3], f64, f64) = ([0.11, 0.035, 0.035], 0.32, 0.012);

/// The room an anvil takes: its horn and its heel overhang the block.
pub(in crate::furniture) fn anvil_extent() -> Extent {
  Extent::floor(BODY[0] + HORN.0 + HEEL.0, BLOCK * 2.0, FACE_HEIGHT)
}

/// An anvil on a block of elm, its horn to the west: a foot spiked to the block, a
/// waist, a body with a hard steel face, a round horn and a square heel, and a hammer
/// lying on the block beside it.
pub(in crate::furniture) fn anvil(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &dark_wood(),
      [BLOCK * 2.0, FACE_HEIGHT, BLOCK * 2.0],
      Vec3::ZERO,
    );

    return;
  }

  kit.turned(
    &dark_wood().on(Surface::Bark),
    &[(BLOCK, 0.0), (BLOCK * BLOCK_TAPER, BLOCK_HEIGHT)],
    BLOCK_SIDES,
    Vec3::ZERO,
  );
  // The sawn top of the block, pale.
  kit.turned(
    &pale_wood(),
    &[
      (BLOCK * BLOCK_TAPER * HEARTWOOD, BLOCK_HEIGHT - SAWN),
      (BLOCK * BLOCK_TAPER * HEARTWOOD, BLOCK_HEIGHT + SAWN),
    ],
    BLOCK_SIDES,
    Vec3::ZERO,
  );

  let foot = BLOCK_HEIGHT + SAWN;
  let body_foot = FACE_HEIGHT - BODY[1];
  // The body sits off-middle so that the horn and the heel overhang by their lengths.
  let body_x = (HORN.0 - HEEL.0) / 2.0;

  kit.worn(&iron(), FOOT, Vec3::new(body_x, foot, 0.0));
  kit.worn(
    &iron(),
    [WAIST.0, body_foot - foot - FOOT[1], WAIST.1],
    Vec3::new(body_x, foot + FOOT[1], 0.0),
  );
  kit.worn(
    &iron(),
    [BODY[0], BODY[1] - FACE, BODY[2]],
    Vec3::new(body_x, body_foot, 0.0),
  );
  kit.worn(
    &steel(),
    [BODY[0] + HEEL.0, FACE, BODY[2]],
    Vec3::new(body_x + HEEL.0 / 2.0, FACE_HEIGHT - FACE, 0.0),
  );
  kit.worn(
    &iron(),
    [HEEL.0, HEEL.1 - FACE, BODY[2]],
    Vec3::new(body_x + (BODY[0] + HEEL.0) / 2.0, FACE_HEIGHT - HEEL.1, 0.0),
  );

  // The horn: a cone lying on its side, its upper edge level with the face.
  let horn = lathe(
    &[(HORN.1, 0.0), (HORN.1 * HORN_TIP, HORN.0)],
    kit.fair_sides(HORN_SIDES),
  )
  .placed(
    &Frame::IDENTITY
      .turned_about(Vec3::Z, FRAC_PI_2)
      .moved(Vec3::new(body_x - BODY[0] / 2.0, FACE_HEIGHT - HORN.1, 0.0)),
  );

  kit.solid(horn, &iron(), Shading::Soft);

  if kit.shows(HAMMER.0[1]) {
    let lying = Vec3::new(body_x, foot, BLOCK * HAMMER_OUT);

    kit.worn(&iron(), HAMMER.0, lying + Vec3::X * (HAMMER.1 / 2.0));
    kit.bar(
      &pale_wood(),
      lying + Vec3::new(-HAMMER.1 / 2.0, HAMMER.0[1] / 2.0, 0.0),
      lying + Vec3::new(HAMMER.1 / 2.0, HAMMER.0[1] / 2.0, 0.0),
      HAMMER.2,
      HORN_SIDES / 2,
    );
  }
}

/// How much narrower the block is at its top than at the floor, where the butt flares.
const BLOCK_TAPER: f64 = 0.9;

/// How far the block's pale sawn top is set in from its bark, as a share of its radius.
const HEARTWOOD: f64 = 0.94;

/// How far the sawn top stands over the bark's edge, in metres: a hair, so it shows.
const SAWN: f64 = 0.003;

/// Thickness of the steel face welded to the anvil's body, in metres: half an inch.
const FACE: f64 = 0.013;

/// The radius of the horn's tip, as a share of its root's.
const HORN_TIP: f64 = 0.15;

/// How far from the middle of the block the hammer lies, as a share of the block's
/// radius: on the smith's side, to the south.
const HAMMER_OUT: f64 = 0.62;
