//! A staved vessel: the cooper's straight-sided work, from a pail to a churn.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lathe;

use super::super::form::faced_out;
use super::super::kit::Kit;
use super::super::palette::{iron, wood};

/// Thickness of the staves and the floor, in metres: half-inch pine, drawn full.
pub(in crate::furniture) const STAVE: f64 = 0.014;

/// How far up inside the floor sits, in metres: let into a croze above the chime.
pub(in crate::furniture) const STAVED_FLOOR: f64 = 0.02;

/// Half the width of a hoop, in metres: a one-inch band.
const HOOP_HALF_WIDTH: f64 = 0.013;

/// Thickness of a hoop as it is drawn, in metres; it stands this far proud of the
/// staves.
pub(in crate::furniture) const STAVED_HOOP: f64 = 0.004;

/// An open staved vessel standing on y = 0 about the origin: `radii` metres at its
/// foot and at its rim, `height` tall, raised from `staves` staves (each a flat face)
/// and bound with a hoop at each of `hoops`, as shares of its height.
pub(in crate::furniture) fn staved(
  kit: &mut Kit,
  radii: (f64, f64),
  height: f64,
  staves: usize,
  hoops: &[f64],
) {
  let radius_at = |share: f64| radii.0 + (radii.1 - radii.0) * share;
  let sides = kit.fair_sides(staves);

  // Flat faces: each side of the turning is one stave.
  kit.solid(
    lathe(
      &[
        (radii.0, 0.0),
        (radii.1, height),
        (radii.1 - STAVE, height),
        (staved_inside(radii, height, STAVED_FLOOR), STAVED_FLOOR),
        (0.0, STAVED_FLOOR),
      ],
      sides,
    ),
    &kit.grained(&wood(), Vec3::Y),
    Shading::Flat,
  );

  // The hoops are a fifth of what the vessel shows: they are kept while it is.
  if !kit.shows(height / 2.0) {
    return;
  }

  for &share in hoops {
    let (low, high) = (
      height * share - HOOP_HALF_WIDTH,
      height * share + HOOP_HALF_WIDTH,
    );
    let (under, over) = (radius_at(low / height), radius_at(high / height));
    let band = lathe(
      &[
        (under + STAVED_HOOP, low),
        (over + STAVED_HOOP, high),
        (over - STAVED_HOOP, high),
        (under - STAVED_HOOP, low),
        (under + STAVED_HOOP, low),
      ],
      sides,
    );

    kit.solid(faced_out(band), &iron(), Shading::Soft);
  }
}

/// The radius of the inside of a staved vessel of `radii` and `height`, `up` metres
/// above the ground: where what it holds meets its staves.
pub(in crate::furniture) fn staved_inside(radii: (f64, f64), height: f64, up: f64) -> f64 {
  radii.0 + (radii.1 - radii.0) * (up / height) - STAVE
}
