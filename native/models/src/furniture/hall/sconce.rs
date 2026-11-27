//! A torch in an iron bracket on a wall.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lump;

use super::super::kit::Kit;
use super::super::palette::{iron, plain, wood_of};
use super::super::piece_extent::{SCONCE_HEIGHT, SCONCE_REACH};

/// Colour of the torch's light. Same value as in
/// `renderer/interiors/furniture/sconce.js`.
const LIGHT: [u8; 3] = [0xff, 0xb0, 0x66];

/// Strength of the torch's light. Same value as in sconce.js.
const LIGHT_POWER: f64 = 5.0;

/// Colour of the torch's haft. Same value as in sconce.js.
const HAFT: [u8; 3] = [0x5a, 0x43, 0x30];

/// Colour of the pitch-soaked rag round the torch's head.
const PITCH: [u8; 3] = [0x1c, 0x18, 0x14];

/// The wall plate: width, height and thickness, in metres. Same values as in sconce.js,
/// the plate a little thicker so it reads from the side.
const PLATE: [f64; 3] = [0.12, 0.3, 0.02];

/// Radius of the bracket's iron, in metres.
const ARM_RADIUS: f64 = 0.012;

/// How far out from the wall the cup that holds the torch is, in metres. Same value as
/// the bracket's reach in sconce.js.
const CUP_REACH: f64 = 0.22;

/// How far below the plate's middle the arm leaves it, in metres. Same value as in
/// sconce.js.
const ARM_DROP: f64 = 0.08;

/// Radius of the cup, in metres.
const CUP_RADIUS: f64 = 0.035;

/// Height of the cup, in metres.
const CUP_HEIGHT: f64 = 0.06;

/// Length of the torch's haft above the cup, in metres.
const HAFT_LENGTH: f64 = 0.24;

/// Radius of the haft, in metres. Same value as in sconce.js.
const HAFT_RADIUS: f64 = 0.022;

/// Radius of the torch's wrapped head, in metres.
const HEAD_RADIUS: f64 = 0.04;

/// Sides of the round parts up close.
const SIDES: usize = 8;

/// Width and height of the torch's flame, in metres: a pitch torch burns with a flame
/// a little wider than its head and a hand and a half tall. (The flame cone in
/// sconce.js was 0.11 wide.)
const FLAME: [f64; 2] = [0.06, 0.18];

/// A torch in an iron bracket, its plate against the wall to the north; `lit` gives it a
/// flame and a light.
pub(in crate::furniture) fn sconce(kit: &mut Kit, lit: bool) {
  let wall = -SCONCE_REACH / 2.0;
  let cup = Vec3::new(0.0, SCONCE_HEIGHT - ARM_DROP, wall + CUP_REACH);
  let head = cup + Vec3::Y * (CUP_HEIGHT + HAFT_LENGTH);

  // The flame wraps the burning head and rises from its middle.
  if lit {
    kit.light(LIGHT, LIGHT_POWER, FLAME, head);
  }

  if kit.is_stand_in() {
    kit.block(
      &iron(),
      [PLATE[0], PLATE[1], CUP_REACH],
      Vec3::new(0.0, SCONCE_HEIGHT - PLATE[1] / 2.0, wall + CUP_REACH / 2.0),
    );

    return;
  }

  kit.block(
    &iron(),
    PLATE,
    Vec3::new(0.0, SCONCE_HEIGHT - PLATE[1] / 2.0, wall + PLATE[2] / 2.0),
  );
  kit.rod(
    &iron(),
    Vec3::new(0.0, SCONCE_HEIGHT - ARM_DROP, wall + PLATE[2] / 2.0),
    cup + Vec3::Y * (CUP_HEIGHT / 2.0),
    (ARM_RADIUS, ARM_RADIUS),
    SIDES,
  );

  if kit.shows(ARM_RADIUS * 2.0) {
    // A stay from the foot of the plate up to the cup.
    kit.rod(
      &iron(),
      Vec3::new(0.0, SCONCE_HEIGHT - PLATE[1] / 2.0, wall + PLATE[2]),
      cup,
      (ARM_RADIUS * STAY, ARM_RADIUS * STAY),
      SIDES,
    );
  }

  kit.turned(
    &iron(),
    &[(CUP_RADIUS * CUP_FOOT, 0.0), (CUP_RADIUS, CUP_HEIGHT)],
    SIDES,
    cup,
  );
  kit.rod(
    &wood_of(HAFT),
    cup + Vec3::Y * (CUP_HEIGHT / 2.0),
    head,
    (HAFT_RADIUS, HAFT_RADIUS * HAFT_FLARE),
    SIDES,
  );
  kit.solid(
    lump(
      HEAD_RADIUS,
      kit.detail.cuts(HEAD_CUTS),
      HEAD_LUMPS,
      HEAD_SEED,
    )
    .moved(head),
    &plain(PITCH),
    Shading::Round,
  );
}

/// How lumpy the torch's wrapped head is, as a share of its radius.
const HEAD_LUMPS: f64 = 0.2;

/// The seed the head's lumps come from. Any fixed number serves.
const HEAD_SEED: u32 = 77;

/// How thick the stay under the arm is beside the arm.
const STAY: f64 = 0.7;

/// How wide the cup is at its foot beside its mouth.
const CUP_FOOT: f64 = 0.7;

/// How much thicker the haft is at its head than in the cup.
const HAFT_FLARE: f64 = 1.2;

/// How many times the lump's ball is cut finer up close: once, 80 faces.
const HEAD_CUTS: u32 = 1;
