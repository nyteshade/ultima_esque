//! A stack of split firewood between two pairs of stakes.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, POST_BROWN};

use super::split_log::split_log;

/// Length, height and depth of the stack, in metres: a quarter of a cord, 8 ft long
/// and 4 ft high of 18 in billets, a month's burning.
const STACK: (f64, f64, f64) = (2.4, 1.1, 0.46);

/// Radius of the logs the billets were quartered from, in metres: 6 to 9 in trees.
const LOG: (f64, f64) = (0.08, 0.115);

/// How far apart the billets' middles lie, as a share of the radius of the logs they
/// were quartered from: a quarter of a log is about 0.8 of that radius across where it
/// is widest, and they are stacked touching.
const PACKING: f64 = 0.8;

/// How much darker the stack's top and ends are than its faces, as a factor: bark and
/// shadowed gaps against split ends.
const BARK_SIDE: f64 = 0.6;

/// How far a billet is pulled out of the stack's face or pushed into it, at most, in
/// metres.
const UNEVEN: f64 = 0.04;

/// How many ways round a billet is turned in turn: the four quarters.
const QUARTERS: usize = 4;

/// Where in its quarter of the turn a billet lies, before it wanders: the middle, with
/// its heart to one corner of the stack's face and its split faces slanting.
const MIDDLE_OF_QUARTER: f64 = 0.5;

/// How far a billet wanders from the middle of its quarter, as a share of a quarter:
/// a fifth, a hand's tilt either way, so that no two lie alike but the faces turned to
/// the light are the same mix in every run of four.
const TURN_WANDER: f64 = 0.2;

/// Radius and height of the four stakes that hold the ends, in metres.
const STAKE: (f64, f64) = (0.03, 1.25);

/// Side of the two bearers the stack lies on, clear of the ground, in metres.
const BEARER: f64 = 0.07;

/// Seed of the stack. Any fixed number serves.
const SEED: u32 = 7_601;

/// Builds the woodpile, its length along x, the billets' ends to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let (long, tall, deep) = STACK;
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let mut chance = Chance::new(SEED, 0);

  kit.collide(Collider::rect(0.0, 0.0, long / 2.0, deep / 2.0, tall));

  if kit.is_horizon() {
    // The stack as one block: bark on its top and ends, where the billets' backs
    // show, and split ends on its two faces.
    kit.boxed(
      [long, tall, deep + UNEVEN - 0.02],
      Vec3::ZERO,
      &Paint::new(super::split_log::STACKED, Surface::Bark).toned(BARK_SIDE),
    );

    for face in [-1.0, 1.0] {
      kit.boxed(
        [long - 0.02, tall - 0.02, 0.01],
        Vec3::Z * (face * (deep + UNEVEN - 0.01) / 2.0),
        &Paint::new(super::split_log::STACKED, Surface::Wood),
      );
    }

    return kit.finish();
  }

  // The bearers the stack lies on, long enough to be seen at every level, and the
  // stakes that hold its ends while a stake is worth drawing.
  for side in [-1.0, 1.0] {
    kit.timber_at([long, BEARER, BEARER], Vec3::Z * (side * deep / 4.0), &dark);

    if !kit.shows(STAKE.0 * 2.0) {
      continue;
    }

    for end in [-1.0, 1.0] {
      let foot = Vec3::new(end * (long / 2.0 - STAKE.0), 0.0, side * deep / 3.0);

      kit.rod(
        (foot, STAKE.0),
        (foot + Vec3::Y * STAKE.1, STAKE.0 * 0.8),
        THIN_SIDES,
        &Paint::new(POST_BROWN, Surface::Wood),
      );
    }
  }

  // Billets are laid in rows, as many at every level but the horizon: the stack's
  // face is its billets' ends, and a stack of fewer, larger billets shows its split
  // faces and its bark to the light in another mix. From far off each is drawn with
  // the fewest faces a quartered log has.
  let pitch = (LOG.0 + LOG.1) / 2.0 * PACKING;
  let rows = whole((tall - BEARER) / (pitch * 0.82)).max(1);
  let across = whole((long - 4.0 * STAKE.0) / pitch).max(1);

  for row in 0..rows {
    let shift = if row % 2 == 1 { pitch / 2.0 } else { 0.0 };

    for at in 0..across {
      let radius = chance.between(LOG.0, LOG.1);
      let x = (real(at) + 0.5) * pitch - real(across) * pitch / 2.0 + shift - pitch / 4.0;
      let y = BEARER + (real(row) + 0.5) * (tall - BEARER) / real(rows);
      // Each lies its own way, but every run of four along a row or up a column
      // takes one in each quarter of the turn, as a stacker tips the next billet
      // round: so the faces turned to the light are the same mix in a stack of a few
      // large billets as in one of many small ones.
      let quarter = real((row + at) % QUARTERS);
      let turn = (quarter + MIDDLE_OF_QUARTER + chance.about(TURN_WANDER)) * TAU / real(QUARTERS);
      // The wedge's heart is set off so that its middle lies at the place in the row.
      let frame = Frame::IDENTITY
        .moved(Vec3::new(-radius * 0.42, -radius * 0.42, 0.0))
        .turned_about(Vec3::Z, turn)
        .moved(Vec3::new(x, y, chance.about(UNEVEN)));

      split_log(&mut kit, radius, deep - UNEVEN, &frame, chance.tone(0.15));
    }
  }

  kit.finish()
}
