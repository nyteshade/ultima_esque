//! An open-air shrine: a ring of pillars on a round dais, round a pale obelisk.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cone, frustum, lathe};

use super::kit::Kit;
use super::palette::{DAIS_STONE, PALE_STONE, STONE_MOTTLE};

/// The dais's three steps, lowest first: radius at the foot, radius at the top and the
/// height of the top above the ground, in metres. The first and last are the two discs
/// of `renderer/models/landmarks/shrine.js` (0.24 and 0.5 m high); a step between them
/// makes each rise 0.17 m, which can be walked up.
const STEPS: [(f64, f64, f64); 3] = [(4.4, 4.3, 0.17), (4.0, 3.9, 0.34), (3.6, 3.5, 0.5)];

/// How many pillars stand in the ring. Same value as in shrine.js.
const PILLARS: usize = 6;

/// Radius of the ring of pillars, in metres. Same value as in shrine.js.
const RING: f64 = 2.6;

/// Height of a pillar, base and capital included, in metres. Same value as in
/// shrine.js: about seven diameters, as a Doric column is.
const PILLAR_HEIGHT: f64 = 4.2;

/// A pillar turned on a lathe: (radius, height above the dais), in metres. A square-
/// edged base, a shaft that swells a little a third of the way up (entasis) from the
/// 0.32 m foot to the 0.28 m neck of shrine.js, a flared capital.
const PILLAR_PROFILE: [(f64, f64); 10] = [
  (0.42, 0.0),
  (0.42, 0.14),
  (0.34, 0.22),
  (0.32, 0.3),
  (0.325, 1.5),
  (0.3, 3.0),
  (0.28, 3.85),
  (0.3, 3.92),
  (0.44, 4.08),
  (0.44, PILLAR_HEIGHT),
];

/// Which points of [`PILLAR_PROFILE`] are the foot and the neck of the shaft.
const SHAFT_FOOT: usize = 3;

/// See [`SHAFT_FOOT`].
const SHAFT_NECK: usize = 6;

/// Radius a pillar blocks a walker with, in metres: its base.
const PILLAR_FOOT: f64 = 0.42;

/// How many sides a pillar has up close.
const PILLAR_SIDES: usize = 20;

/// The ring beam the pillars carry, in section: inner radius, outer radius and height,
/// in metres. shrine.js has a 0.34 m band at radius 2.95 and a torus on it; this is the
/// one beam they stood for, centred on the pillars.
const BEAM: (f64, f64, f64) = (2.25, 2.95, 0.4);

/// How many sides the dais and the ring beam have up close.
const ROUND_SIDES: usize = 48;

/// Side of the obelisk's plinth, in metres.
const PLINTH_SIDE: f64 = 1.1;

/// Height of the obelisk's plinth, in metres.
const PLINTH_HEIGHT: f64 = 0.45;

/// Half the diagonal of the obelisk's shaft at its foot and at its shoulder, in metres.
/// shrine.js has a four-sided cone of radius 0.5 at the foot.
const SHAFT: (f64, f64) = (0.5, 0.3);

/// Height of the obelisk's shaft, in metres. With the plinth and the point the obelisk
/// tops out at 6 m, where the four-sided cone of shrine.js does.
const SHAFT_HEIGHT: f64 = 4.5;

/// Height of the obelisk's point, in metres.
const POINT_HEIGHT: f64 = 0.55;

/// Sides of the obelisk.
const OBELISK_SIDES: usize = 4;

/// Colour of the obelisk. Same value as in shrine.js.
const OBELISK: [u8; 3] = [0xf1, 0xe9, 0xc9];

/// Colour of the lowest step. Same value as the lower disc in shrine.js.
const LOW_STEP: [u8; 3] = [0xa9, 0xa5, 0x99];

/// Builds the shrine. The way in is from the south, between two pillars.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pale = Paint::new(PALE_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let round = kit.sides(ROUND_SIDES);
  let top = STEPS[STEPS.len() - 1].2;
  let mut below = 0.0;

  for (at, (foot, crown, height)) in STEPS.into_iter().enumerate() {
    let color = if at == 0 { LOW_STEP } else { DAIS_STONE };

    if at == STEPS.len() - 1 || !kit.is_horizon() {
      kit.add(
        &frustum(foot, crown, height - below, round).moved(Vec3::Y * below),
        &Paint::new(color, Surface::Masonry).mottled(STONE_MOTTLE),
        Shading::Soft,
      );
    }

    below = height;
  }

  if kit.is_horizon() {
    // From the horizon the colonnade is one pale drum, with the obelisk's point showing
    // over it.
    let colonnade = PILLAR_HEIGHT + BEAM.2;
    let obelisk = PLINTH_HEIGHT + SHAFT_HEIGHT + POINT_HEIGHT;
    let shaft = frustum(SHAFT.0, SHAFT.1 / 2.0, obelisk, OBELISK_SIDES);

    kit.drum((RING, RING), colonnade, Vec3::Y * top, PILLAR_SIDES, &pale);
    kit.add(&shaft.moved(Vec3::Y * top), &pale, Shading::Flat);

    return kit.finish();
  }

  for at in 0..PILLARS {
    // Half a step round from due south, so the south lies between two pillars.
    let turn = TAU * (real(at) + 0.5) / real(PILLARS);
    let foot = Vec3::Z.turned_y(turn) * RING + Vec3::Y * top;

    if kit.is_close() {
      kit.add(
        &lathe(&PILLAR_PROFILE, kit.sides(PILLAR_SIDES)).moved(foot),
        &pale,
        Shading::Soft,
      );
    } else {
      kit.drum(
        (PILLAR_PROFILE[SHAFT_FOOT].0, PILLAR_PROFILE[SHAFT_NECK].0),
        PILLAR_HEIGHT,
        foot,
        PILLAR_SIDES,
        &pale,
      );
    }

    kit.collide(Collider::round(
      foot.x,
      foot.z,
      PILLAR_FOOT,
      top + PILLAR_HEIGHT,
    ));
  }

  let (inner, outer, height) = BEAM;
  let under = top + PILLAR_HEIGHT;
  let beam = [
    (outer, under),
    (outer, under + height),
    (inner, under + height),
    (inner, under),
    (outer, under),
  ];

  kit.add(&lathe(&beam, round), &pale, Shading::Soft);

  let stone = Paint::new(OBELISK, Surface::Stone);
  // A four-sided frustum has its corners on the axes; a quarter of a quarter turn
  // squares its faces to them.
  let squared = |height: f64| Frame::IDENTITY.turned_y(FRAC_PI_4).moved(Vec3::Y * height);

  kit.boxed(
    [PLINTH_SIDE, PLINTH_HEIGHT, PLINTH_SIDE],
    Vec3::Y * top,
    &pale,
  );
  kit.add(
    &frustum(SHAFT.0, SHAFT.1, SHAFT_HEIGHT, OBELISK_SIDES).placed(&squared(top + PLINTH_HEIGHT)),
    &stone,
    Shading::Flat,
  );
  kit.add(
    &cone(SHAFT.1, POINT_HEIGHT, OBELISK_SIDES)
      .placed(&squared(top + PLINTH_HEIGHT + SHAFT_HEIGHT)),
    &stone,
    Shading::Flat,
  );
  kit.collide(Collider::rect(
    0.0,
    0.0,
    PLINTH_SIDE / 2.0,
    PLINTH_SIDE / 2.0,
    top + SHAFT_HEIGHT,
  ));
  kit.finish()
}
