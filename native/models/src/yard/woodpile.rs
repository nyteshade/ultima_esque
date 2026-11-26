//! A stack of split firewood, with the chopping block beside it.

use std::f64::consts::FRAC_PI_2;

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::cylinder;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, TIMBER};

/// Length of a log, in metres. Same value as in
/// `renderer/interiors/yard/woodpile.js`: cut to fit a hearth.
const LOG_LENGTH: f64 = 0.9;

/// Radius of a log, least and most, in metres. woodpile.js has 0.13 throughout.
const LOG_RADIUS: (f64, f64) = (0.115, 0.14);

/// How many logs lie in a row.
const ACROSS: usize = 7;

/// How many rows the stack is high: to waist height.
const ROWS: usize = 4;

/// How much of a log's height each row adds to the stack: round logs bedded in the
/// hollows of the row below rise by sin 60° of their width.
const NESTLING: f64 = 0.866;

/// Sides of a log: split wood is angular. Same value as in woodpile.js.
const LOG_SIDES: usize = 6;

/// Side of the stakes that hold the stack's ends, in metres.
const STAKE: f64 = 0.07;

/// How far from the stack's middle each pair of stakes stands, as a share of a log's
/// length: at the quarter points.
const STAKE_ASIDE: f64 = 0.25;

/// How much wider the chopping block is at its foot, and narrower at its top, than its
/// radius, in metres. Same value as in woodpile.js.
const BLOCK_TAPER: f64 = 0.01;

/// Radius and height of the chopping block, in metres. Same values as in woodpile.js.
const BLOCK: (f64, f64) = (0.27, 0.45);

/// Where the chopping block stands: x and z, in metres. Same values as in woodpile.js.
const BLOCK_AT: (f64, f64) = (1.5, 0.2);

/// Length and thickness of the axe's haft, in metres. From woodpile.js.
const HAFT: (f64, f64) = (0.7, 0.04);

/// How far the axe leans from upright, in radians. Same value as in woodpile.js.
const AXE_LEAN: f64 = 0.5;

/// Size of the axe's head: length, height and thickness, in metres. Same values as in
/// woodpile.js.
const HEAD: [f64; 3] = [0.2, 0.14, 0.03];

/// Colours of the logs, row by row in turn. Same values as in woodpile.js.
const LOGS: [[u8; 3]; 2] = [[0x8a, 0x6a, 0x42], [0x7a, 0x5c, 0x3c]];

/// Colour of the chopping block. Same value as in woodpile.js.
const BLOCK_COLOR: [u8; 3] = [0x6b, 0x4a, 0x2e];

/// Colour of the axe's head. Same value as in woodpile.js.
const STEEL: [u8; 3] = [0x9a, 0xa0, 0xa8];

/// Seed of the logs' sizes. Any fixed number serves.
const SEED: u32 = 7_103;

/// Builds the woodpile, its logs lying north–south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pitch = LOG_RADIUS.1 * 2.0;
  let (width, height) = (
    pitch * real(ACROSS),
    pitch * (1.0 + real(ROWS - 1) * NESTLING),
  );
  let lying = Frame::IDENTITY.turned_about(Vec3::X, FRAC_PI_2);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    width / 2.0 + STAKE,
    LOG_LENGTH / 2.0,
    height,
  ));
  kit.collide(Collider::round(BLOCK_AT.0, BLOCK_AT.1, BLOCK.0, BLOCK.1));

  if kit.is_close() {
    let mut rng = Mulberry32::new(SEED);

    for row in 0..ROWS {
      // Each row beds into the hollows of the one below: half a log along, and lower
      // than a full log's height.
      let nestled = row % 2;

      for log in 0..ACROSS - nestled {
        let radius = LOG_RADIUS.0 + (LOG_RADIUS.1 - LOG_RADIUS.0) * rng.next_f64();
        let at = Vec3::new(
          (real(log) + 0.5 + real(nestled) / 2.0) * pitch - width / 2.0,
          real(row) * pitch * NESTLING + LOG_RADIUS.1,
          -LOG_LENGTH / 2.0 + (rng.next_f64() - 0.5) * STAKE,
        );
        let shape = cylinder(radius, LOG_LENGTH, LOG_SIDES).placed(&lying.moved(at));

        kit.add(
          &shape,
          &Paint::new(LOGS[row % LOGS.len()], Surface::Bark),
          Shading::Flat,
        );
      }
    }
  } else {
    kit.boxed(
      [width, height, LOG_LENGTH],
      Vec3::ZERO,
      &Paint::new(LOGS[0], Surface::Bark),
    );
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  let stake = Paint::new(DARK_TIMBER, Surface::Wood);

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      let foot = Vec3::new(
        side * (width / 2.0 + STAKE / 2.0),
        0.0,
        end * LOG_LENGTH * STAKE_ASIDE,
      );

      kit.boxed([STAKE, height + STAKE, STAKE], foot, &stake);
    }
  }

  let stump = Vec3::new(BLOCK_AT.0, 0.0, BLOCK_AT.1);

  kit.drum(
    (BLOCK.0 + BLOCK_TAPER, BLOCK.0 - BLOCK_TAPER),
    BLOCK.1,
    stump,
    ROUND_SIDES,
    &Paint::new(BLOCK_COLOR, Surface::Bark),
  );

  if kit.shows(HAFT.1 * 2.0) {
    let bite = stump + Vec3::Y * BLOCK.1;
    let grip = bite + Vec3::Y.turned_about(Vec3::Z, AXE_LEAN) * HAFT.0;
    let head = Frame::IDENTITY.turned_about(Vec3::Z, AXE_LEAN).moved(bite);

    kit.rod(
      (bite, HAFT.1 / 2.0),
      (grip, HAFT.1 / 2.0),
      THIN_SIDES,
      &Paint::new(TIMBER, Surface::Wood),
    );
    kit.add(
      &crate::shape::block(HEAD[0], HEAD[1], HEAD[2]).placed(&head),
      &Paint::new(STEEL, Surface::Metal),
      Shading::Flat,
    );
  }

  kit.finish()
}
