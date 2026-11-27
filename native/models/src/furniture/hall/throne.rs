//! A high-backed throne on a stone dais.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::prism;

use super::super::bedding::tick;
use super::super::kit::Kit;
use super::super::palette::{cloth, gold, stone};
use super::super::piece_extent::{DAIS_DEPTH, DAIS_WIDTH, THRONE_HEIGHT};

/// Height of each of the dais's two steps, in metres: a low riser, to be climbed with
/// dignity. Together they are the 0.3 m of the dais in
/// `renderer/interiors/furniture/throne.js`.
const STEP: f64 = 0.15;

/// How much smaller the upper step is than the lower, all round, in metres: a tread.
const TREAD: f64 = 0.28;

/// Width of the throne's seat, in metres. Same value as in throne.js.
const SEAT_WIDTH: f64 = 1.1;

/// Depth of the throne from front to back, in metres. Same value as in throne.js.
const SEAT_DEPTH: f64 = 1.0;

/// Height of the seat above the dais, in metres: a little over a chair's, with a
/// cushion.
const SEAT_HEIGHT: f64 = 0.5;

/// Thickness of the back, in metres. Same value as in throne.js.
const BACK: f64 = 0.2;

/// Width of each side of the throne, which carries the arm, in metres.
const SIDE: f64 = 0.14;

/// Height of the arms above the seat, in metres: where an elbow rests.
const ARM_HEIGHT: f64 = 0.28;

/// Height of the finials on the back's corners, in metres.
const FINIAL: f64 = 0.22;

/// Radius of a finial's ball, in metres.
const FINIAL_RADIUS: f64 = 0.07;

/// Sides of a finial up close.
const FINIAL_SIDES: usize = 10;

/// How much higher the back's pointed middle is than its shoulders, in metres.
const CREST: f64 = 0.3;

/// Thickness of the cushion and of the cloth on the back, in metres.
const PADDING: f64 = 0.06;

/// How far in from the back's edges its cloth panel stops, in metres. Same proportion
/// as the 0.9 m cloth on the 1.1 m back in throne.js.
const PANEL_INSET: f64 = 0.1;

/// A gilded throne on a dais of two stone steps, its back to the north: sides that carry
/// the arms, a pointed back with a finial on each shoulder, and a cushion and back
/// panel of `color` cloth.
pub(in crate::furniture) fn throne(kit: &mut Kit, color: [u8; 3]) {
  if kit.is_stand_in() {
    kit.block(&stone(), [DAIS_WIDTH, STEP * 2.0, DAIS_DEPTH], Vec3::ZERO);
    kit.block(
      &gold(),
      [SEAT_WIDTH, THRONE_HEIGHT - STEP * 2.0, BACK],
      Vec3::new(0.0, STEP * 2.0, -SEAT_DEPTH / 2.0 + BACK / 2.0),
    );

    return;
  }

  let floor = STEP * 2.0;
  let seat = floor + SEAT_HEIGHT;
  let back_z = -SEAT_DEPTH / 2.0 + BACK / 2.0;
  let shoulders = THRONE_HEIGHT - FINIAL - CREST;

  kit.worn(&stone(), [DAIS_WIDTH, STEP, DAIS_DEPTH], Vec3::ZERO);
  kit.worn(
    &stone(),
    [DAIS_WIDTH - TREAD * 2.0, STEP, DAIS_DEPTH - TREAD * 2.0],
    Vec3::Y * STEP,
  );

  // The seat's box, between the two sides.
  kit.worn(
    &gold(),
    [
      SEAT_WIDTH - SIDE * 2.0,
      SEAT_HEIGHT - PADDING,
      SEAT_DEPTH - BACK,
    ],
    Vec3::new(0.0, floor, BACK / 2.0),
  );

  for side in [-1.0, 1.0] {
    let x = side * (SEAT_WIDTH - SIDE) / 2.0;

    kit.worn(
      &gold(),
      [SIDE, SEAT_HEIGHT + ARM_HEIGHT, SEAT_DEPTH - BACK],
      Vec3::new(x, floor, BACK / 2.0),
    );

    if kit.shows(FINIAL_RADIUS) {
      kit.turned_to(
        &gold(),
        &KNOB,
        (FINIAL_RADIUS, FINIAL),
        FINIAL_SIDES,
        Vec3::new(x, shoulders, back_z),
      );
      // A smaller knob ends each arm.
      kit.turned_to(
        &gold(),
        &KNOB,
        (FINIAL_RADIUS * ARM_KNOB, FINIAL * ARM_KNOB),
        FINIAL_SIDES,
        Vec3::new(x, seat + ARM_HEIGHT, SEAT_DEPTH / 2.0 - SIDE / 2.0),
      );
    }
  }

  // The back: straight to the shoulders, then rising to a point in the middle.
  let half = SEAT_WIDTH / 2.0;
  let outline = [
    (-half, 0.0),
    (half, 0.0),
    (half, shoulders - floor),
    (0.0, shoulders - floor + CREST),
    (-half, shoulders - floor),
  ];
  let slab = |outline: &[(f64, f64)], from: f64, to: f64| {
    prism(
      outline,
      Vec3::new(0.0, floor, from),
      Vec3::new(0.0, floor, to),
      Vec3::Y,
    )
  };

  kit.solid(
    slab(&outline, -SEAT_DEPTH / 2.0, -SEAT_DEPTH / 2.0 + BACK),
    &gold(),
    Shading::Flat,
  );

  let dyed = cloth(color);
  let inner = half - PANEL_INSET;
  let panel = [
    (-inner, seat - floor),
    (inner, seat - floor),
    (inner, shoulders - floor - PANEL_INSET),
    (0.0, shoulders - floor + CREST - PANEL_INSET * 2.0),
    (-inner, shoulders - floor - PANEL_INSET),
  ];

  kit.solid(
    slab(
      &panel,
      -SEAT_DEPTH / 2.0 + BACK,
      -SEAT_DEPTH / 2.0 + BACK + PADDING / 2.0,
    ),
    &dyed,
    Shading::Flat,
  );
  // The cushion: a stuffed tick, not a board.
  tick(
    kit,
    &dyed,
    [
      SEAT_WIDTH - SIDE * 2.0,
      PADDING * CUSHION,
      SEAT_DEPTH - BACK - PADDING,
    ],
    Vec3::new(0.0, seat - PADDING, BACK / 2.0),
    0.0,
  );

  if !kit.shows(FINIAL_RADIUS) {
    return;
  }

  // The carving: a finial on the point of the back, crockets up both its slopes, and a
  // sunk panel in each side.
  kit.turned_to(
    &gold(),
    &KNOB,
    (FINIAL_RADIUS, FINIAL),
    FINIAL_SIDES,
    Vec3::new(0.0, shoulders + CREST, back_z),
  );

  for side in [-1.0, 1.0] {
    for crocket in 1..=CROCKETS {
      let share = crate::number::real(crocket) / crate::number::real(CROCKETS + 1);
      let at = Vec3::new(
        side * half * (1.0 - share),
        shoulders + CREST * share,
        back_z,
      );

      kit.turned_to(
        &gold(),
        &KNOB,
        (FINIAL_RADIUS * CROCKET, FINIAL * CROCKET),
        FINIAL_SIDES,
        at,
      );
    }

    let out = side * (SEAT_WIDTH / 2.0 + PANEL_PROUD / 2.0 - PANEL_PROUD);
    let (panel_depth, panel_height) = (SEAT_DEPTH - BACK, SEAT_HEIGHT + ARM_HEIGHT);

    for (y, height) in [
      (floor, PANEL_INSET),
      (floor + panel_height - PANEL_INSET, PANEL_INSET),
    ] {
      kit.worn(
        &gold().toned(CARVED_TONE),
        [PANEL_PROUD * 2.0, height, panel_depth],
        Vec3::new(out, y, BACK / 2.0),
      );
    }

    for z in [-1.0, 1.0] {
      kit.worn(
        &gold().toned(CARVED_TONE),
        [PANEL_PROUD * 2.0, panel_height, PANEL_INSET],
        Vec3::new(
          out,
          floor,
          BACK / 2.0 + z * (panel_depth - PANEL_INSET) / 2.0,
        ),
      );
    }
  }
}

/// How much thicker than the back's cloth the seat's cushion is.
const CUSHION: f64 = 2.0;

/// How many crockets climb each slope of the back's crest.
const CROCKETS: usize = 3;

/// How large a crocket is beside a finial.
const CROCKET: f64 = 0.5;

/// How far the frames of the sides' sunk panels stand proud, in metres.
const PANEL_PROUD: f64 = 0.012;

/// How much brighter the carved frames are than the flat gilding: their edges catch
/// the light.
const CARVED_TONE: f64 = 1.12;

/// How large the knob that ends an arm is beside a finial of the back.
const ARM_KNOB: f64 = 0.7;

/// A finial's outline as (share of its radius, share of its height): a neck, a ball
/// and a point.
const KNOB: [(f64, f64); 5] = [(0.5, 0.0), (0.4, 0.2), (1.0, 0.55), (0.6, 0.85), (0.0, 1.0)];
