//! A great wheel: the spinner's walking wheel.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::form::faced_out;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, linen, wood};
use super::super::piece::Piece;

/// Length of the wheel's bench, in metres: four and a half feet.
const BENCH: f64 = 1.35;

/// The bench: its thickness and width, in metres. A slab of oak.
const SLAB: (f64, f64) = (0.06, 0.2);

/// Height of the top of the bench, in metres.
const BENCH_HEIGHT: f64 = 0.45;

/// Radius of the wheel, in metres: great wheels are three and a half to five feet
/// across, turned by hand as the spinner walks back from the spindle.
const WHEEL: f64 = 0.55;

/// The wheel's rim: its width along the axle and its thickness, in metres. A thin
/// hoop of bent ash.
const RIM: (f64, f64) = (0.05, 0.018);

/// Sides the rim is cut into, up close.
const RIM_SIDES: usize = 36;

/// How many spokes the wheel has.
const SPOKES: usize = 10;

/// Radius of a spoke, in metres.
const SPOKE: f64 = 0.01;

/// Sides of a spoke up close.
const SPOKE_SIDES: usize = 6;

/// The hub: its radius and its length along the axle, in metres.
const HUB: (f64, f64) = (0.045, 0.12);

/// Side of the post that carries the wheel, and of the one that carries the spindle,
/// in metres.
const POST: f64 = 0.06;

/// Height of the spindle above the floor, in metres: the spinner's hip.
const SPINDLE_HEIGHT: f64 = 0.95;

/// The spindle: its radius and length, in metres. An iron pin with a wooden whorl.
const SPINDLE: (f64, f64) = (0.005, 0.26);

/// Radius of the yarn wound on the spindle, in metres.
const COP: f64 = 0.028;

/// Half the thickness of the drive band as it is drawn, in metres: a waxed cord.
const BAND: f64 = 0.004;

/// Radius of a leg of the bench at the floor and at the slab, in metres.
const LEG: (f64, f64) = (0.022, 0.028);

/// How far the legs' feet stand out beyond the slab each side, in metres.
const LEG_SPLAY: f64 = 0.14;

/// Depth of the room the wheel takes, in metres: the splay of its legs.
const DEPTH: f64 = SLAB.1 + LEG_SPLAY * 2.0;

/// How far the wheel's rim clears the bench, in metres.
const CLEAR: f64 = 0.06;

/// Height of the wheel's axle above the floor, in metres.
const AXLE: f64 = BENCH_HEIGHT + WHEEL + CLEAR;

/// The room a great wheel takes.
pub(in crate::furniture) fn spinning_wheel_extent() -> Extent {
  Extent::floor(BENCH + WHEEL, DEPTH, AXLE + WHEEL)
}

/// A great wheel: a slab bench on three legs, a post at its west end carrying the big
/// wheel, a post at its east end carrying the spindle with its yarn, and a cord from
/// one to the other.
pub(in crate::furniture) fn spinning_wheel(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let west = -(BENCH + WHEEL) / 2.0;
  let wheel_x = west + WHEEL;
  let bench_x = west + WHEEL / 2.0 + BENCH / 2.0;
  let spindle_x = bench_x + BENCH / 2.0 - POST;
  let under = BENCH_HEIGHT - SLAB.0;
  // The wheel hangs on the south side of its post.
  let wheel_z = POST / 2.0 + HUB.1 / 2.0;

  kit.worn(
    &wood(),
    [BENCH, SLAB.0, SLAB.1],
    Vec3::new(bench_x, under, 0.0),
  );

  for (x, z) in [
    (bench_x - BENCH / 2.0 + POST, -1.0),
    (bench_x - BENCH / 2.0 + POST, 1.0),
    (bench_x + BENCH / 2.0 - POST, 0.0),
  ] {
    kit.leg(
      &dark_wood(),
      Vec3::new(x, 0.0, z * (DEPTH / 2.0 - LEG.0)),
      Vec3::new(x, under + SLAB.0 / 2.0, z * SLAB.1 / 4.0),
      LEG,
      SPOKE_SIDES + 2,
    );
  }

  kit.worn(
    &dark_wood(),
    [POST, AXLE + POST / 2.0 - BENCH_HEIGHT, POST],
    Vec3::new(wheel_x, BENCH_HEIGHT, 0.0),
  );
  kit.worn(
    &dark_wood(),
    [POST, SPINDLE_HEIGHT + POST / 2.0 - BENCH_HEIGHT, POST],
    Vec3::new(spindle_x, BENCH_HEIGHT, 0.0),
  );

  // The wheel is turned lying flat, then stood on its edge with its axle north-south.
  let stood = Frame::IDENTITY
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::new(wheel_x, AXLE, wheel_z - RIM.0 / 2.0));
  let (outer, inner) = (WHEEL, WHEEL - RIM.1);
  let rim = lathe(
    &[
      (outer, 0.0),
      (outer, RIM.0),
      (inner, RIM.0),
      (inner, 0.0),
      (outer, 0.0),
    ],
    kit.fair_sides(RIM_SIDES),
  );

  // The rim is bent round from felloes: its grain runs round it, about the axle.
  let (axle, middle) = (stood.direction(Vec3::Y), stood.point(Vec3::ZERO));

  kit.solid_along(
    faced_out(rim).placed(&stood),
    &wood(),
    Shading::Soft,
    move |point| axle.cross(point - middle),
  );

  // The hub is turned, its grain along the axle.
  kit.solid(
    lathe(
      &[(HUB.0, 0.0), (HUB.0, HUB.1)],
      kit.fair_sides(SPOKE_SIDES * 2),
    )
    .placed(
      &Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(Vec3::new(wheel_x, AXLE, POST / 2.0)),
    ),
    &kit.grained(&dark_wood(), axle),
    Shading::Soft,
  );

  let hub = Vec3::new(wheel_x, AXLE, wheel_z);

  // The spokes are thin, but together they are a third of what the wheel covers.
  if kit.shows(WHEEL) {
    for spoke in 0..SPOKES {
      let (sin, cos) = (TAU * real(spoke) / real(SPOKES)).sin_cos();
      let out = Vec3::new(cos, sin, 0.0);

      kit.bar(
        &dark_wood(),
        hub + out * HUB.0,
        hub + out * (inner + RIM.1 / 2.0),
        SPOKE,
        SPOKE_SIDES,
      );
    }
  }

  let pin = Vec3::new(spindle_x, SPINDLE_HEIGHT, wheel_z);

  if kit.shows(COP) {
    kit.bar(
      &iron(),
      pin - Vec3::Z * (SPINDLE.1 / 2.0),
      pin + Vec3::Z * (SPINDLE.1 / 2.0).min(DEPTH / 2.0 - wheel_z),
      SPINDLE.0,
      SPOKE_SIDES,
    );
    kit.solid(
      lathe(
        &[(SPINDLE.0, 0.0), (COP, COP), (SPINDLE.0, COP * COP_LENGTH)],
        kit.fair_sides(SPOKE_SIDES * 2),
      )
      .placed(
        &Frame::IDENTITY
          .turned_about(Vec3::X, FRAC_PI_2)
          .moved(pin - Vec3::Z * (COP * COP_LENGTH / 2.0)),
      ),
      &linen(),
      Shading::Soft,
    );
  }

  if kit.shows(WHEEL) {
    // The cord runs from the top and the bottom of the wheel to the spindle.
    for side in [-1.0, 1.0] {
      kit.bar(
        &linen(),
        hub + Vec3::Y * (side * (WHEEL - BAND * 2.0)),
        pin + Vec3::Y * (side * SPINDLE.0),
        BAND,
        BAND_SIDES,
      );
    }
  }
}

/// How long the cone of yarn on the spindle is, in its own radii.
const COP_LENGTH: f64 = 4.0;

/// Sides of the drive band: a square cord at every level.
const BAND_SIDES: usize = 4;
