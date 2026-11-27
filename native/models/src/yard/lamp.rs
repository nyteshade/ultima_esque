//! A street lamp: an iron post with a ladder bar, carrying a glazed lantern.

use std::f64::consts::FRAC_PI_4;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, MarkerKind, Model};
use crate::shape::{cone, lathe};

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::IRON;

/// The post, turned on a lathe: (radius, height) in metres. A stepped foot, a moulded
/// base, a reeded shaft with a collar, and a cup under the lantern. The heights are
/// those of `renderer/interiors/yard/lamp.js`: the lantern's floor is 2.88 m up, where
/// a lamplighter reaches it from three rungs of his ladder.
const POST: [(f64, f64); 16] = [
  (0.17, 0.0),
  (0.17, 0.1),
  (0.13, 0.14),
  (0.13, 0.26),
  (0.1, 0.32),
  (0.085, 0.4),
  (0.07, 0.9),
  (0.085, 0.93),
  (0.085, 0.98),
  (0.065, 1.02),
  (0.055, 2.3),
  (0.075, 2.33),
  (0.075, 2.38),
  (0.05, 2.42),
  (0.05, 2.8),
  (0.2, 2.88),
];

/// Which points of [`POST`] the post is drawn through from far off: its foot, the top
/// of its base, the foot and head of its shaft, and the cup.
const FAR_POINTS: [usize; 6] = [0, 4, 6, 10, 14, 15];

/// Height of the lantern's floor, in metres. Same value as in lamp.js, near enough.
const FLOOR: f64 = 2.88;

/// Half the lantern's width at its floor and at its top, in metres: it flares
/// upward. The floor is the same value as in lamp.js (a 0.42 m plate).
const HALF: (f64, f64) = (0.16, 0.21);

/// Height of the lantern's glazed part, in metres. Same value as in lamp.js.
const GLAZED: f64 = 0.4;

/// Side of the lantern's four corner bars, in metres.
const BAR: f64 = 0.022;

/// Radius of the lantern's four-sided cap over its corners, in metres. Same value as in
/// lamp.js.
const CAP_RADIUS: f64 = 0.32;

/// Height of the cap, in metres. Same value as in lamp.js.
const CAP_HEIGHT: f64 = 0.25;

/// Height of the ladder bar and half its length, in metres: the lamplighter's ladder
/// leans on it.
const LADDER_BAR: (f64, f64) = (2.36, 0.3);

/// How many sides the post has up close.
const SIDES: usize = 16;

/// Colour of the lamp's light. Same value as the street lamps' light in
/// `renderer/interiors/build-plan.js`.
const GLOW: [u8; 3] = [0xff, 0xc2, 0x7a];

/// How strong the lamp is after dark, in the browser version's point-light units. Same
/// value as in build-plan.js.
const POWER: f64 = 22.0;

/// Radius the post blocks a walker with, in metres. Same value as in lamp.js.
const FOOT: f64 = 0.12;

/// Sides of the lantern: one per pane.
const PANES: usize = 4;

/// Builds the lamp.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let iron = Paint::new(IRON, Surface::Metal);
  let light = Vec3::Y * FLOOR;
  let square = Frame::IDENTITY.turned_y(FRAC_PI_4);
  let corner = std::f64::consts::SQRT_2;

  kit.collide(Collider::round(0.0, 0.0, FOOT, FLOOR + GLAZED + CAP_HEIGHT));
  kit.mark(
    MarkerKind::Light {
      color: GLOW,
      power: POWER,
      flame: [0.0; 2],
    },
    light + Vec3::Y * (GLAZED / 2.0),
  );

  let outline: Vec<(f64, f64)> = POST
    .iter()
    .enumerate()
    .filter(|(number, _)| kit.is_close() || FAR_POINTS.contains(number))
    .map(|(_, &point)| point)
    .collect();

  kit.add(&kit.turned(&outline, SIDES), &iron, Shading::Soft);
  // The lit panes: a four-sided body flaring upward.
  kit.place(
    lathe(
      &[
        (HALF.0 * corner * 0.94, 0.0),
        (HALF.1 * corner * 0.94, GLAZED),
      ],
      PANES,
    ),
    &square.moved(light),
    &Paint::new(GLOW, Surface::LitGlass),
    Shading::Flat,
  );
  kit.place(
    cone(CAP_RADIUS, CAP_HEIGHT, PANES),
    &square.moved(light + Vec3::Y * GLAZED),
    &iron,
    Shading::Flat,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  for (east, south) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
    kit.beam(
      light + Vec3::new(east * HALF.0, 0.0, south * HALF.0),
      light + Vec3::new(east * HALF.1, GLAZED, south * HALF.1),
      BAR,
      BAR,
      &iron,
    );
  }

  kit.rod(
    (Vec3::new(-LADDER_BAR.1, LADDER_BAR.0, 0.0), 0.014),
    (Vec3::new(LADDER_BAR.1, LADDER_BAR.0, 0.0), 0.014),
    THIN_SIDES,
    &iron,
  );

  if kit.is_close() {
    // The finial on the cap and the frame round the top of the panes.
    kit.rod(
      (light + Vec3::Y * (GLAZED + CAP_HEIGHT - 0.02), 0.025),
      (light + Vec3::Y * (GLAZED + CAP_HEIGHT + 0.09), 0.0),
      THIN_SIDES,
      &iron,
    );
    kit.boxed(
      [HALF.1 * 2.0 + BAR, BAR, HALF.1 * 2.0 + BAR],
      light + Vec3::Y * (GLAZED - BAR / 2.0),
      &iron,
    );
  }

  kit.finish()
}
