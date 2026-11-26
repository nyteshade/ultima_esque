//! A street lamp on a post.

use std::f64::consts::FRAC_PI_4;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, MarkerKind, Model};
use crate::shape::{cone, lathe};

use crate::landmark::kit::Kit;
use crate::landmark::palette::IRON;

/// The post turned on a lathe: (radius, height), in metres. The 0.09 m foot, 0.06 m
/// neck and 2.9 m height are from `renderer/interiors/yard/lamp.js`, with a flared base
/// to stand on: the lantern hangs above a rider's head.
const POST: [(f64, f64); 6] = [
  (0.16, 0.0),
  (0.16, 0.12),
  (0.09, 0.3),
  (0.07, 1.4),
  (0.06, 2.82),
  (0.21, 2.88),
];

/// Height of the lantern's floor, in metres. Same value as in lamp.js, near enough.
const FLOOR: f64 = 2.88;

/// Half the lantern's width, in metres. Same value as in lamp.js (a 0.42 m plate).
const HALF: f64 = 0.21;

/// Thickness of the lantern's floor plate, in metres. Same value as in lamp.js.
const PLATE: f64 = 0.06;

/// Height of the lantern's glazed part, in metres. Same value as in lamp.js.
const GLAZED: f64 = 0.4;

/// Half the width of the light inside, in metres. Same value as in lamp.js.
const LIGHT_HALF: f64 = 0.15;

/// Side of the lantern's four corner bars, in metres.
const BAR: f64 = 0.025;

/// Radius of the lantern's four-sided cap over its corners, in metres. Same value as in
/// lamp.js.
const CAP_RADIUS: f64 = 0.32;

/// Height of the cap, in metres. Same value as in lamp.js.
const CAP_HEIGHT: f64 = 0.25;

/// How many sides the post has up close.
const SIDES: usize = 12;

/// Colour of the lamp's light. Same value as the street lamps' light in
/// `renderer/interiors/build-plan.js`.
const GLOW: [u8; 3] = [0xff, 0xc2, 0x7a];

/// How strong the lamp is after dark, in the browser version's point-light units. Same
/// value as in build-plan.js.
const POWER: f64 = 22.0;

/// Radius the post blocks a walker with, in metres. Same value as in lamp.js.
const FOOT: f64 = 0.12;

/// Sides of the lantern's cap: one per pane.
const PANES: usize = 4;

/// Builds the lamp.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let iron = Paint::new(IRON, Surface::Metal);
  let light = Vec3::Y * (FLOOR + PLATE);

  kit.add(&lathe(&POST, kit.sides(SIDES)), &iron, Shading::Soft);
  kit.boxed(
    [LIGHT_HALF * 2.0, GLAZED, LIGHT_HALF * 2.0],
    light,
    &Paint::new(GLOW, Surface::Glow),
  );
  kit.add(
    &cone(CAP_RADIUS, CAP_HEIGHT, PANES).placed(
      &Frame::IDENTITY
        .turned_y(FRAC_PI_4)
        .moved(light + Vec3::Y * GLAZED),
    ),
    &iron,
    Shading::Flat,
  );
  kit.collide(Collider::round(0.0, 0.0, FOOT, FLOOR + GLAZED + CAP_HEIGHT));
  kit.mark(
    MarkerKind::Light {
      color: GLOW,
      power: POWER,
    },
    light + Vec3::Y * (GLAZED / 2.0),
  );

  if kit.shows(BAR * 2.0) {
    kit.boxed([HALF * 2.0, PLATE, HALF * 2.0], Vec3::Y * FLOOR, &iron);

    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
      let corner = light + Vec3::new(x, 0.0, z) * (HALF - BAR);

      kit.boxed([BAR, GLAZED, BAR], corner, &iron);
    }
  }

  kit.finish()
}
