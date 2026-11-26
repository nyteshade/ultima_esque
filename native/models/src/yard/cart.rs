//! A two-wheeled cart, resting on its shafts.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cylinder, torus};

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, IRON, TIMBER};

/// Radius of a wheel, in metres. A farm cart's wheels are 1.2 to 1.5 m across, to ride
/// over ruts; the browser version's (`renderer/interiors/yard/cart.js`) were 1.1 m.
const WHEEL: f64 = 0.65;

/// Thickness of the wheel's rim, as a radius in metres: felloes 3 inches deep.
const RIM: f64 = 0.04;

/// How far each side of the middle the wheels stand, in metres. Same value as in
/// cart.js: a track of 1.9 m, as wide as the ruts of old roads.
const TRACK: f64 = 0.95;

/// How many spokes a wheel has: twelve, two to a felloe.
const SPOKES: usize = 12;

/// Radius of a spoke, in metres.
const SPOKE: f64 = 0.022;

/// Radius and length of a wheel's hub, in metres.
const HUB: (f64, f64) = (0.1, 0.24);

/// Radius of the axle, in metres.
const AXLE: f64 = 0.04;

/// Width and length of the cart's bed, in metres. Same values as in cart.js.
const BED: (f64, f64) = (1.7, 2.6);

/// Thickness of the bed's planks, in metres.
const BED_THICKNESS: f64 = 0.05;

/// How many planks the bed is laid from.
const BED_PLANKS: usize = 6;

/// Gap between the bed's planks, in metres.
const BED_GAP: f64 = 0.01;

/// Height of the cart's sides above the bed, in metres. Same value as in cart.js.
const SIDE: f64 = 0.5;

/// Thickness of the side boards, in metres.
const BOARD: f64 = 0.03;

/// Side of the stakes that hold the side boards, in metres.
const STAKE: f64 = 0.06;

/// How many stakes hold each side.
const STAKES: usize = 4;

/// Length of the shafts beyond the bed, in metres. Same value as in cart.js.
const SHAFT: f64 = 2.0;

/// How far each side of the middle the shafts are, in metres. Same value as in cart.js.
const SHAFT_ASIDE: f64 = 0.6;

/// Side of a shaft, in metres. Same value as in cart.js.
const SHAFT_SIDE: f64 = 0.08;

/// Height of the shafts' tips, in metres: resting on the ground.
const SHAFT_TIP: f64 = 0.06;

/// The sacks in the cart: x, z and radius, in metres. Same values as in cart.js.
const SACKS: [(f64, f64, f64); 3] = [(-0.3, -0.5, 0.34), (0.35, 0.2, 0.34), (-0.1, -0.1, 0.3)];

/// How flat a sack lies, as height over width. Same value as in cart.js.
const SACK_SQUAT: f64 = 0.7;

/// How many times a sack's surface is cut finer up close.
const SACK_CUTS: u32 = 2;

/// How far a full sack is out of round, as a share.
const SACK_LUMPINESS: f64 = 0.12;

/// How many sides a wheel has up close: at 0.65 m each is 15 cm of rim.
const WHEEL_SIDES: usize = 28;

/// Colour of the sacks. Same value as in cart.js.
const SACK: [u8; 3] = [0xc9, 0xb4, 0x8a];

/// Colour of the side boards. Same value as in cart.js.
const BOARDS: [u8; 3] = [0x6a, 0x4e, 0x32];

/// Half the width and half the length the cart blocks a walker with, and how far south
/// of the axle that box's middle is, in metres: the bed and most of the shafts.
const BLOCKED: (f64, f64, f64) = (1.05, 2.0, 0.7);

/// Builds the cart, its shafts to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let boards = Paint::new(BOARDS, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let (width, length) = BED;
  let floor = WHEEL + AXLE;
  let sideways = Frame::IDENTITY.turned_about(Vec3::Z, -FRAC_PI_2);

  kit.collide(Collider::rect(
    0.0,
    BLOCKED.2,
    BLOCKED.0,
    BLOCKED.1,
    floor + SIDE,
  ));

  for side in [-1.0, 1.0] {
    let middle = Vec3::new(side * TRACK, WHEEL, 0.0);

    if kit.is_close() {
      kit.add(
        &torus(
          WHEEL - RIM,
          RIM,
          kit.sides(WHEEL_SIDES),
          kit.sides(THIN_SIDES),
        )
        .placed(&sideways.moved(middle)),
        &dark,
        Shading::Soft,
      );
      kit.add(
        &cylinder(HUB.0, HUB.1, kit.sides(ROUND_SIDES))
          .placed(&sideways.moved(middle - Vec3::X * (HUB.1 / 2.0))),
        &iron,
        Shading::Soft,
      );

      for spoke in 0..SPOKES {
        let out = Vec3::Y.turned_about(Vec3::X, TAU * real(spoke) / real(SPOKES));

        kit.rod(
          (middle + out * HUB.0, SPOKE),
          (middle + out * (WHEEL - RIM), SPOKE),
          THIN_SIDES,
          &timber,
        );
      }
    } else {
      let disc = cylinder(WHEEL, RIM * 2.0, kit.sides(WHEEL_SIDES))
        .placed(&sideways.moved(middle - Vec3::X * RIM));

      kit.add(&disc, &dark, Shading::Soft);
    }
  }

  if kit.is_horizon() {
    kit.boxed([width, SIDE, length], Vec3::Y * floor, &boards);

    return kit.finish();
  }

  kit.rod(
    (Vec3::new(-TRACK, WHEEL, 0.0), AXLE),
    (Vec3::new(TRACK, WHEEL, 0.0), AXLE),
    THIN_SIDES,
    &dark,
  );

  let planks = if kit.is_close() { BED_PLANKS } else { 1 };

  for plank in 0..planks {
    let across = width / real(planks);
    let x = (real(plank) + 0.5) * across - width / 2.0;

    kit.boxed(
      [across - BED_GAP, BED_THICKNESS, length],
      Vec3::new(x, floor, 0.0),
      &timber,
    );
  }

  let rail = floor + BED_THICKNESS;

  for side in [-1.0, 1.0] {
    let x = side * (width / 2.0 - BOARD / 2.0);

    kit.boxed([BOARD, SIDE, length], Vec3::new(x, rail, 0.0), &boards);

    if kit.is_close() {
      for stake in 0..STAKES {
        let z = (real(stake) / real(STAKES - 1) - 0.5) * (length - STAKE);

        kit.boxed(
          [STAKE, SIDE + STAKE, STAKE],
          Vec3::new(x + side * (BOARD + STAKE) / 2.0, rail, z),
          &dark,
        );
      }
    }

    // The shaft runs under the bed and on to rest its tip on the ground.
    let under = Vec3::new(side * SHAFT_ASIDE, floor - SHAFT_SIDE / 2.0, -length / 2.0);
    let front = Vec3::new(under.x, under.y, length / 2.0);

    kit.beam(under, front, SHAFT_SIDE, SHAFT_SIDE, &dark);
    kit.beam(
      front,
      Vec3::new(under.x, SHAFT_TIP, length / 2.0 + SHAFT),
      SHAFT_SIDE,
      SHAFT_SIDE,
      &dark,
    );
  }

  kit.boxed(
    [width, SIDE, BOARD],
    Vec3::new(0.0, rail, -length / 2.0 + BOARD / 2.0),
    &boards,
  );

  for (at, (x, z, radius)) in SACKS.into_iter().enumerate() {
    let stacked = if at == SACKS.len() - 1 {
      radius * SACK_SQUAT * 2.0
    } else {
      0.0
    };
    let frame = Frame::IDENTITY
      .scaled(Vec3::new(1.0, SACK_SQUAT, 1.0))
      .moved(Vec3::new(
        x,
        rail + radius * SACK_SQUAT + stacked * SACK_SQUAT,
        z,
      ));

    kit.rock(
      radius,
      SACK_CUTS,
      SACK_LUMPINESS,
      u32::try_from(at).unwrap_or(0),
      &frame,
      &Paint::new(SACK, Surface::Cloth),
    );
  }

  kit.finish()
}
