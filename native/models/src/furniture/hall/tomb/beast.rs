//! The beast at an effigy's feet: a lion couchant, for courage.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::{ball, tube};

use super::super::super::form::rounded;
use super::super::super::kit::Kit;

/// The lion's body: half its length, half its width and half its height, in the
/// effigy's heads. A lion carved small, the length of the knight's two feet side by
/// side and a little more.
const BODY: (f64, f64, f64) = (1.05, 0.5, 0.42);

/// Radius of the lion's head, in heads.
const HEAD: f64 = 0.36;

/// Radius of the mane behind and under the head, in heads.
const MANE: f64 = 0.5;

/// The muzzle: its radius and how far it stands out from the head, in heads.
const MUZZLE: (f64, f64) = (0.2, 0.3);

/// A forepaw stretched out before the chest: its length and its radius, in heads.
const PAW: (f64, f64) = (0.55, 0.14);

/// Radius of the tail, in heads.
const TAIL: f64 = 0.07;

/// Sides of the body up close.
const SIDES: usize = 14;

/// How many times the head's and the mane's balls are cut finer, up close.
const CUTS: u32 = 2;

/// A lion couchant of `paint` lying across the slab at `at` (the middle of its
/// underside), its length east to west and its head to the east, raised and turned to
/// look up the tomb; `head` is the height of the effigy's head in metres, the unit it
/// is carved to.
pub(super) fn beast(kit: &mut Kit, paint: &Paint, at: Vec3, head: f64) {
  let (half_length, half_width, half_height) = (BODY.0 * head, BODY.1 * head, BODY.2 * head);
  let middle = at + Vec3::Y * half_height;
  let reach = Vec3::X * (half_length - half_height);

  // The haunches are fuller than the chest.
  kit.body(
    paint,
    &rounded(
      &[
        (middle - reach, half_width, half_height),
        (middle, half_width * WAIST, half_height * WAIST),
        (middle + reach, half_width * CHEST, half_height),
      ],
      Vec3::Z,
      Vec3::Y,
      ENDS,
    ),
    SIDES,
  );

  if !kit.shows(HEAD * head) {
    return;
  }

  let neck = middle + Vec3::new(half_length - half_height, half_height * NECK_RISE, 0.0);
  let cuts = kit.detail.cuts(CUTS);

  kit.solid(ball(MANE * head, cuts).moved(neck), paint, Shading::Round);

  let skull = neck + Vec3::new(HEAD * head / 2.0, MANE * head / 2.0, -HEAD * head / 2.0);

  kit.solid(ball(HEAD * head, cuts).moved(skull), paint, Shading::Round);
  kit.solid(
    ball(MUZZLE.0 * head, cuts)
      .moved(skull + Vec3::new(0.0, -MUZZLE.0 * head / 2.0, -MUZZLE.1 * head)),
    paint,
    Shading::Round,
  );

  for side in [-1.0, 1.0] {
    let shoulder = middle
      + Vec3::new(
        half_length - half_height,
        0.0,
        side * half_width * CHEST / 2.0,
      );
    let from = Vec3::new(shoulder.x, at.y + PAW.1 * head, shoulder.z);

    kit.body(
      paint,
      &rounded(
        &[
          (from, PAW.1 * head, PAW.1 * head),
          (from + Vec3::X * (PAW.0 * head), PAW.1 * head, PAW.1 * head),
        ],
        Vec3::Z,
        Vec3::Y,
        ENDS,
      ),
      SIDES / 2,
    );
  }

  // The mane: a ruff of locks round the neck, behind the head.
  for lock in 0..LOCKS {
    let angle = std::f64::consts::TAU * crate::number::real(lock) / crate::number::real(LOCKS);
    let out = Vec3::new(-LOCK_BACK, angle.sin(), angle.cos()) * (MANE * head);

    kit.solid(
      ball(MANE * head * LOCK, cuts.saturating_sub(1)).moved(neck + out),
      paint,
      Shading::Round,
    );
  }

  // The haunches, gathered under the body, and a hind paw showing before each.
  for side in [-1.0, 1.0] {
    let hip = middle
      + Vec3::new(
        -half_length + half_height,
        -half_height * HAUNCH_LOW,
        side * half_width * HAUNCH_OUT,
      );

    kit.solid(
      ball(half_height * HAUNCH, cuts).moved(hip),
      paint,
      Shading::Round,
    );

    let from = Vec3::new(hip.x, at.y + PAW.1 * head, hip.z);

    kit.body(
      paint,
      &rounded(
        &[
          (from, PAW.1 * head, PAW.1 * head),
          (from + Vec3::X * (PAW.0 * head), PAW.1 * head, PAW.1 * head),
        ],
        Vec3::Z,
        Vec3::Y,
        ENDS,
      ),
      SIDES / 2,
    );
  }

  // The tail, laid forward along the back.
  let root = middle + Vec3::new(-half_length + TAIL * head, 0.0, 0.0);
  let path = [
    (root, TAIL * head),
    (
      root + Vec3::new(TAIL * head, half_height, half_width / 2.0),
      TAIL * head,
    ),
    (
      middle + Vec3::new(0.0, half_height * WAIST, half_width / 2.0),
      TAIL * head,
    ),
    (
      middle + Vec3::new(half_length / 3.0, half_height * WAIST, half_width / 3.0),
      TAIL * head * TUFT,
    ),
  ];

  kit.solid(tube(&path, kit.fair_sides(SIDES / 2)), paint, Shading::Soft);
}

/// How much slimmer the lion is at its waist than at its haunches.
const WAIST: f64 = 0.85;

/// How wide the lion's chest is beside its haunches.
const CHEST: f64 = 0.9;

/// How many steps round each end of the body and the paws off.
const ENDS: usize = 3;

/// How far above the middle of the body the neck rises, in half body heights.
const NECK_RISE: f64 = 0.7;

/// How much thicker the tuft at the end of the tail is than the tail.
const TUFT: f64 = 1.8;

/// How many locks of mane stand round the lion's neck.
const LOCKS: usize = 7;

/// The size of a lock of the mane beside the mane's own radius.
const LOCK: f64 = 0.42;

/// How far behind the middle of the mane its ruff of locks stands, in mane radii.
const LOCK_BACK: f64 = 0.35;

/// The radius of a haunch, in half body heights.
const HAUNCH: f64 = 0.95;

/// How far below the middle of the body a haunch's middle lies, in half body heights.
const HAUNCH_LOW: f64 = 0.15;

/// How far out from the middle a haunch stands, as a share of the body's half-width.
const HAUNCH_OUT: f64 = 0.75;
