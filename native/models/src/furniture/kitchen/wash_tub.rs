//! A wash tub.

use crate::math::Vec3;
use crate::mesh::Shading;

use super::super::extent::Extent;
use super::super::form::draped;
use super::super::home::{STAVED_FLOOR, STAVED_HOOP, staved, staved_inside};
use super::super::kit::Kit;
use super::super::palette::{linen, water, wood};
use super::super::piece::Piece;

/// Radius of the tub at its rim, in metres: two and a half feet across, a half
/// hogshead sawn down.
const RIM: f64 = 0.4;

/// Radius of the tub at its foot, in metres.
const FOOT: f64 = 0.36;

/// Height of the tub's staves, in metres: knee height, to wash at kneeling or bent.
const HEIGHT: f64 = 0.42;

/// How many staves the tub has.
const STAVES: usize = 30;

/// Where its hoops sit, as shares of its height.
const HOOPS: [f64; 2] = [0.15, 0.75];

/// The two lugs left long above the rim to lift it by: each one's width, how far it
/// stands over the rim and its thickness, in metres.
const LUG: [f64; 3] = [0.1, 0.09, 0.02];

/// How full the tub is, as a share of its height.
const FILLED: f64 = 0.65;

/// The cloth hung over the rim to soak: its width and how far it hangs each side, in
/// metres.
const WASHING: (f64, f64) = (0.3, 0.22);

/// The room a wash tub takes.
pub(in crate::furniture) fn wash_tub_extent() -> Extent {
  Extent::round(RIM + STAVED_HOOP, HEIGHT + LUG[1])
}

/// A wash tub: a broad low staved tub with two lugs, full of water, a wet cloth over
/// its rim.
pub(in crate::furniture) fn wash_tub(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let radii = (FOOT, RIM);

  staved(kit, radii, HEIGHT, STAVES, &HOOPS);
  kit.turned(
    &water(),
    &[
      (staved_inside(radii, HEIGHT, STAVED_FLOOR), 0.0),
      (
        staved_inside(radii, HEIGHT, HEIGHT * FILLED),
        HEIGHT * FILLED - STAVED_FLOOR,
      ),
    ],
    STAVES,
    Vec3::Y * STAVED_FLOOR,
  );

  for side in [-1.0, 1.0] {
    kit.worn(
      &wood(),
      LUG,
      Vec3::new(0.0, HEIGHT - LUG[2], side * (RIM - LUG[2] / 2.0)),
    );
  }

  if kit.shows(WASHING.1) {
    // Over the east rim: down the outside and down into the water.
    let over = draped(1, WASHING_STEPS, |u, v| {
      let across = (v * 2.0 - 1.0) * WASHING_SPREAD;

      Vec3::new(
        RIM - RIM * WASHING_INSIDE + across,
        HEIGHT + WASHING_OFF - WASHING.1 * across.abs() / WASHING_SPREAD,
        (u - 0.5) * WASHING.0,
      )
    });

    kit.sheet(over, &linen(), Shading::Soft);
  }
}

/// Strips the washing is cut into over the rim.
const WASHING_STEPS: usize = 4;

/// How far each side of the rim's line the washing reaches, in metres.
const WASHING_SPREAD: f64 = 0.012;

/// How far inside the rim's outer edge the washing's fold lies, as a share of the
/// rim's radius: on the middle of the staves' thickness.
const WASHING_INSIDE: f64 = 0.02;

/// How far the washing's fold stands over the rim, in metres: its own thickness.
const WASHING_OFF: f64 = 0.004;
