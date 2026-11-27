//! A staved wooden bucket with a rope bail.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::tube;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{rope, water, wood};
use super::super::piece::Piece;
use super::staved::{STAVED_FLOOR, STAVED_HOOP, staved, staved_inside};

/// Radius of the bucket at its rim, in metres: a two-gallon pail is a foot across.
const RIM: f64 = 0.155;

/// Radius of the bucket at its foot, in metres: pails taper by an inch a side.
const FOOT: f64 = 0.125;

/// Height of the bucket's staves, in metres: ten to eleven inches.
const HEIGHT: f64 = 0.27;

/// How many staves a bucket has: eighteen two-inch staves make a foot-wide pail, and
/// that many flat faces read as round.
const STAVES: usize = 18;

/// Where the two hoops sit, as shares of the height.
const HOOPS: [f64; 2] = [0.18, 0.78];

/// How full the bucket is, as a share of its height.
const FILLED: f64 = 0.7;

/// Radius of the rope bail, in metres: half-inch hemp.
const BAIL: f64 = 0.007;

/// How high the bail stands over the rim, in metres: it is drawn held up, as it sits
/// when it is stiff with wet, so the bucket reads as one from across a room.
const BAIL_RISE: f64 = 0.14;

/// How many straight lengths the bail's arc is drawn in, up close.
const BAIL_STEPS: usize = 10;

/// Sides of the bail's rope.
const BAIL_SIDES: usize = 6;

/// The room a bucket takes.
pub(in crate::furniture) fn bucket_extent() -> Extent {
  Extent::round(RIM + STAVED_HOOP, HEIGHT + BAIL_RISE + BAIL)
}

/// A bucket of water: tapering staves, two iron hoops, and a rope bail from ear to ear.
pub(in crate::furniture) fn bucket(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  staved(kit, (FOOT, RIM), HEIGHT, STAVES, &HOOPS);
  kit.turned(
    &water(),
    &[
      (staved_inside((FOOT, RIM), HEIGHT, STAVED_FLOOR), 0.0),
      (
        staved_inside((FOOT, RIM), HEIGHT, HEIGHT * FILLED),
        HEIGHT * FILLED - STAVED_FLOOR,
      ),
    ],
    STAVES,
    Vec3::Y * STAVED_FLOOR,
  );

  if kit.shows(BAIL_RISE) {
    let steps = kit.detail.bands(BAIL_STEPS).max(2);
    let reach = RIM - super::staved::STAVE / 2.0;
    let path: Vec<(Vec3, f64)> = (0..=steps)
      .map(|step| {
        let angle = PI * real(step) / real(steps);

        (
          Vec3::new(
            reach * angle.cos(),
            HEIGHT - BAIL + BAIL_RISE * angle.sin(),
            0.0,
          ),
          BAIL,
        )
      })
      .collect();

    kit.solid(
      tube(&path, kit.fair_sides(BAIL_SIDES)),
      &rope(),
      Shading::Soft,
    );
  }
}
