//! A full sack.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{lathe, torus};

use super::super::kit::Kit;
use super::super::palette::{cloth, plain};
use super::super::piece::Piece;
use super::super::piece_extent::{SACK_HEIGHT, SACK_RADIUS};

/// Colour of sacking: unbleached hemp.
const SACKING: [u8; 3] = [0xb5, 0xa4, 0x7c];

/// Colour of the cord that ties the neck.
const CORD: [u8; 3] = [0x6b, 0x4a, 0x2e];

/// Sides of the sack up close.
const SIDES: usize = 14;

/// The sack's outline as (share of its radius, share of its height): a flat bottom, a
/// belly that has slumped low, a tied neck and a ruffled mouth.
const OUTLINE: [(f64, f64); 9] = [
  (0.78, 0.0),
  (0.9, 0.08),
  (0.92, 0.3),
  (0.8, 0.55),
  (0.5, 0.74),
  (0.24, 0.82),
  (0.22, 0.86),
  (0.36, 0.96),
  (0.3, 1.0),
];

/// How far the sack leans over at its top, in metres: grain settles to one side.
const LEAN: f64 = 0.02;

/// How deep the creases in the sacking are, as a share of its radius.
const CREASE: f64 = 0.035;

/// How many creases run down the sack.
const CREASES: f64 = 5.0;

/// Radius of the cord, in metres.
const CORD_RADIUS: f64 = 0.008;

/// A full sack standing on end, tied at the neck.
pub(in crate::furniture) fn sack(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &cloth(SACKING));

    return;
  }

  let profile: Vec<(f64, f64)> = OUTLINE
    .iter()
    .map(|&(out, up)| (out * SACK_RADIUS, up * SACK_HEIGHT))
    .collect();
  let body = lathe(&profile, kit.detail.sides(SIDES)).bent(|point| {
    let share = point.y / SACK_HEIGHT;
    let angle = point.z.atan2(point.x);
    let creased = 1.0 - CREASE * (1.0 + (angle * CREASES).sin()) / 2.0 * share;

    Vec3::new(
      point.x * creased + LEAN * share * share,
      point.y,
      point.z * creased,
    )
  });

  kit.solid(
    body,
    &cloth(SACKING).mottled(SACKING_MOTTLE),
    Shading::Round,
  );

  if kit.shows(CORD_RADIUS * CORD_SEEN) {
    let (neck, at) = (OUTLINE[TIED].0 * SACK_RADIUS, OUTLINE[TIED].1 * SACK_HEIGHT);
    let lean = LEAN * (at / SACK_HEIGHT) * (at / SACK_HEIGHT);
    let cord =
      torus(neck, CORD_RADIUS, kit.detail.sides(SIDES), CORD_SIDES).moved(Vec3::new(lean, at, 0.0));

    kit.solid(cord, &plain(CORD), Shading::Soft);
  }
}

/// Which point of [`OUTLINE`] the cord is tied round: the narrowest.
const TIED: usize = 6;

/// Sides of the cord's cross-section.
const CORD_SIDES: usize = 4;

/// How far the colour of sacking wanders: a coarse weave.
const SACKING_MOTTLE: f64 = 0.08;

/// How many of the cord's radii across the tied neck is, for deciding when it is near
/// enough to be seen: the cord shows as a band its own width, twice its radius, doubled
/// because it is dark on pale.
const CORD_SEEN: f64 = 4.0;
