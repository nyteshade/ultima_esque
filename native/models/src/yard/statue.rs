//! A stone statue on a pedestal.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::{ball, lathe, tube};

use crate::landmark::kit::Kit;
use crate::landmark::palette::{GREY_STONE, STONE_MOTTLE};

/// Side and height of the step the pedestal stands on, in metres. Same values as in
/// `renderer/interiors/yard/statue.js`.
const STEP: (f64, f64) = (1.6, 0.3);

/// Side and height of the pedestal's die, in metres. Side from statue.js; its 1.2 m
/// height is shared between the die and the cornice.
const DIE: (f64, f64) = (1.1, 1.0);

/// Side and height of the pedestal's cornice, in metres.
const CORNICE: (f64, f64) = (1.3, 0.2);

/// The robed figure turned on a lathe: (radius, height above the pedestal), in metres.
/// A hem, the fall of the robe, a waist, shoulders and a neck: 1.6 m to the chin, so
/// that with the head the figure stands 1.9 m, a little over life size as statues are.
const ROBE: [(f64, f64); 9] = [
  (0.36, 0.0),
  (0.34, 0.08),
  (0.27, 0.6),
  (0.2, 1.05),
  (0.22, 1.25),
  (0.25, 1.42),
  (0.2, 1.52),
  (0.08, 1.56),
  (0.07, 1.62),
];

/// Which point of [`ROBE`] is the shoulders.
const SHOULDERS: usize = 5;

/// How many times the head's surface is cut finer up close.
const HEAD_CUTS: u32 = 2;

/// How much narrower the figure is front to back than across the shoulders.
const FLATNESS: f64 = 0.72;

/// Radius of the head and the height of its middle above the pedestal, in metres.
const HEAD: (f64, f64) = (0.13, 1.74);

/// Height of the shoulders above the pedestal, in metres.
const SHOULDER: f64 = 1.4;

/// How far each side of the middle the shoulders are, in metres.
const SHOULDER_ASIDE: f64 = 0.24;

/// Radius of an arm at the shoulder and at the wrist, in metres.
const ARM: (f64, f64) = (0.07, 0.045);

/// The lowered arm, from the shoulder: its elbow and its hand, in metres.
const LOWERED: [Vec3; 2] = [Vec3::new(-0.34, 1.05, 0.06), Vec3::new(-0.3, 0.78, 0.16)];

/// The raised arm, from the shoulder: its elbow and its hand, in metres. statue.js
/// raises the figure's right arm the same way.
const RAISED: [Vec3; 2] = [Vec3::new(0.42, 1.5, 0.08), Vec3::new(0.52, 1.85, 0.12)];

/// How many sides the figure has up close.
const SIDES: usize = 20;

/// Colour of the figure. Same value as `stone` in statue.js.
const FIGURE: [u8; 3] = [0xb9, 0xb5, 0xaa];

/// Builds the statue, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIGURE, Surface::Stone).mottled(STONE_MOTTLE);
  let base = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let top = STEP.1 + DIE.1 + CORNICE.1;
  let stand = Frame::IDENTITY
    .scaled(Vec3::new(1.0, 1.0, FLATNESS))
    .moved(Vec3::Y * top);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    STEP.0 / 2.0,
    STEP.0 / 2.0,
    top + HEAD.1,
  ));
  kit.boxed([DIE.0, STEP.1 + DIE.1, DIE.0], Vec3::ZERO, &stone);

  if kit.is_horizon() {
    // From the horizon the figure is one tapering block.
    kit.drum(
      (ROBE[0].0, ROBE[SHOULDERS].0),
      HEAD.1,
      Vec3::Y * top,
      SIDES,
      &stone,
    );

    return kit.finish();
  }

  kit.add(
    &lathe(&ROBE, kit.sides(SIDES)).placed(&stand),
    &stone,
    Shading::Soft,
  );

  kit.boxed([STEP.0, STEP.1, STEP.0], Vec3::ZERO, &base);
  kit.boxed(
    [CORNICE.0, CORNICE.1, CORNICE.0],
    Vec3::Y * (STEP.1 + DIE.1),
    &stone,
  );
  kit.add(
    &ball(HEAD.0, detail.cuts(HEAD_CUTS)).moved(Vec3::Y * (top + HEAD.1)),
    &stone,
    Shading::Round,
  );

  for (side, [elbow, hand]) in [(-1.0, LOWERED), (1.0, RAISED)] {
    let lifted = |point: Vec3| point + Vec3::Y * top;
    let shoulder = lifted(Vec3::new(side * SHOULDER_ASIDE, SHOULDER, 0.0));
    let path = [
      (shoulder, ARM.0),
      (lifted(elbow), (ARM.0 + ARM.1) / 2.0),
      (lifted(hand), ARM.1),
    ];

    kit.add(&tube(&path, kit.sides(SIDES / 2)), &stone, Shading::Soft);
  }

  kit.finish()
}
