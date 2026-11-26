//! An iron-bound chest.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::prism;

use super::super::kit::Kit;
use super::super::palette::{gold, iron, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{CHEST_DEPTH, CHEST_HEIGHT, CHEST_WIDTH};

/// How far the iron bands stand proud of the wood, in metres: a strap an eighth of an
/// inch thick.
const BAND_PROUD: f64 = 0.004;

/// Width of an iron band, in metres.
const BAND_WIDTH: f64 = 0.05;

/// Height of the chest's body to where the lid sits, in metres.
const BODY_HEIGHT: f64 = 0.36;

/// How many flat pieces the lid's curve is cut into up close.
const LID_BANDS: usize = 8;

/// Where the three bands are, as shares of the chest's length from its middle.
const BANDS_AT: [f64; 3] = [-0.36, 0.0, 0.36];

/// The lock plate: width, height and thickness, in metres.
const LOCK: [f64; 3] = [0.09, 0.11, 0.012];

/// A chest with a domed lid, bound with three iron bands, with a lock plate in front.
pub(in crate::furniture) fn chest(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let (width, depth) = (
    CHEST_WIDTH - BAND_PROUD * 2.0,
    CHEST_DEPTH - BAND_PROUD * 2.0 - LOCK[2] * 2.0,
  );
  let rise = CHEST_HEIGHT - BAND_PROUD - BODY_HEIGHT;
  let bands = kit.detail.bands(LID_BANDS).max(2);
  // The lid's end: half an ellipse over the body.
  let arch = |half: f64, rise: f64| -> Vec<(f64, f64)> {
    (0..=bands)
      .map(|at| {
        let angle = PI * real(at) / real(bands);

        (half * angle.cos(), rise * angle.sin())
      })
      .collect()
  };

  kit.worn(&wood(), [width, BODY_HEIGHT, depth], Vec3::ZERO);
  kit.solid(
    prism(
      &arch(depth / 2.0, rise),
      Vec3::new(-width / 2.0, BODY_HEIGHT, 0.0),
      Vec3::new(width / 2.0, BODY_HEIGHT, 0.0),
      Vec3::Y,
    ),
    &wood(),
    Shading::Soft,
  );

  if kit.shows(BAND_WIDTH) {
    for share in BANDS_AT {
      let x = share * width;

      kit.block(
        &iron(),
        [BAND_WIDTH, BODY_HEIGHT, depth + BAND_PROUD * 2.0],
        Vec3::new(x, 0.0, 0.0),
      );
      kit.solid(
        prism(
          &arch(depth / 2.0 + BAND_PROUD, rise + BAND_PROUD),
          Vec3::new(x - BAND_WIDTH / 2.0, BODY_HEIGHT, 0.0),
          Vec3::new(x + BAND_WIDTH / 2.0, BODY_HEIGHT, 0.0),
          Vec3::Y,
        ),
        &iron(),
        Shading::Soft,
      );
    }

    kit.block(
      &gold(),
      LOCK,
      Vec3::new(
        0.0,
        BODY_HEIGHT - LOCK[1] * LOCK_BELOW_LID,
        depth / 2.0 + BAND_PROUD + LOCK[2] / 2.0,
      ),
    );
  }
}

/// How much of the lock plate is on the body, below the lid's edge; the rest is the
/// hasp over the lid.
const LOCK_BELOW_LID: f64 = 0.7;
