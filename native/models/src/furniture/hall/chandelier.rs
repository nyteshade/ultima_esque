//! A wheel of candles hung from the roof.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::lathe;

use super::super::extent::{Extent, Standing};
use super::super::form::faced_out;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron};
use super::super::wares::{tallow, taper, taper_light};

/// Radius of the wheel, in metres: a cart wheel's 1.2 m across, which is what the
/// first of these were.
const RADIUS: f64 = 0.6;

/// The wheel's rim: its width across and its height, in metres. A felloe of four-inch
/// oak.
const RIM: (f64, f64) = (0.09, 0.07);

/// Sides the rim is cut into round the wheel, up close.
const RIM_SIDES: usize = 32;

/// How many spokes cross the wheel.
const SPOKES: usize = 4;

/// A spoke's width and height, in metres.
const SPOKE: (f64, f64) = (0.05, 0.05);

/// How many candles stand round the rim.
const CANDLES: usize = 8;

/// Radius and height of each candle, in metres.
const CANDLE: (f64, f64) = (0.018, 0.16);

/// Height of each flame, in metres.
const FLAME: f64 = 0.05;

/// Radius of the iron cup each candle stands in, in metres.
const CUP: f64 = 0.04;

/// Sides of a cup up close.
const CUP_SIDES: usize = 10;

/// How far above the wheel the four hanging chains meet, in metres.
const GATHER: f64 = 0.55;

/// Half the thickness of a chain as it is drawn, in metres: a bar the weight of a
/// half-inch link chain.
const CHAIN: f64 = 0.009;

/// Sides of a chain: a square bar at every level.
const CHAIN_SIDES: usize = 4;

/// How far below the wheel's rim the room it is given starts, in metres: nothing hangs
/// below the rim.
const UNDER: f64 = 0.0;

/// Colour of the candles' light. Same value as in
/// `renderer/interiors/furniture/candle.js`.
const LIGHT: [u8; 3] = [0xff, 0xc2, 0x7a];

/// Strength of the wheel's light: eight candles of 1.6, less what the wheel itself
/// shadows.
const LIGHT_POWER: f64 = 10.0;

/// The room a wheel of candles takes when it hangs `chain` metres below the roof by
/// its single chain. Its foot is the underside of the wheel and its height reaches the
/// roof: stand it lifted so its top meets the ceiling or a beam.
pub(in crate::furniture) fn chandelier_extent(chain: f64) -> Extent {
  Extent::round(RADIUS, UNDER + RIM.1 + GATHER + chain.max(0.0)).standing(Standing::Top)
}

/// A wheel of candles: a wooden wheel with four spokes, eight candles in iron cups
/// round its rim, four chains gathered to a ring over its hub and one chain `chain`
/// metres long up to the roof.
pub(in crate::furniture) fn chandelier(kit: &mut Kit, chain: f64) {
  let top = chandelier_extent(chain).height;
  let rim_top = UNDER + RIM.1;
  let candle_at = |candle: usize| {
    let angle = TAU * (real(candle) + 0.5) / real(CANDLES);

    Vec3::new(angle.cos(), 0.0, angle.sin()) * (RADIUS - RIM.0 / 2.0) + Vec3::Y * rim_top
  };

  // Each candle carries its share of the wheel's light, at its own flame.
  for candle in 0..CANDLES {
    taper_light(
      kit,
      (candle_at(candle), CANDLE.0, CANDLE.1),
      FLAME,
      (LIGHT, LIGHT_POWER / real(CANDLES)),
    );
  }

  let (outer, inner) = (RADIUS, RADIUS - RIM.0);
  // From the horizon the wheel is a disc; nearer, a ring.
  let rim = if kit.is_stand_in() {
    lathe(
      &[(outer, UNDER), (outer, rim_top)],
      kit.fair_sides(RIM_SIDES),
    )
  } else {
    lathe(
      &[
        (outer, UNDER),
        (outer, rim_top),
        (inner, rim_top),
        (inner, UNDER),
        (outer, UNDER),
      ],
      kit.fair_sides(RIM_SIDES),
    )
  };

  // The wheel's rim is bent from a steamed lath: its grain runs round it (and, at the
  // middle of the horizon's disc, where there is no round, across it).
  kit.solid_along(faced_out(rim), &dark_wood(), Shading::Soft, |point| {
    Vec3::Y.cross(point).unit_or(Vec3::X)
  });
  kit.bar(
    &iron(),
    Vec3::Y * (rim_top + GATHER),
    Vec3::Y * top,
    CHAIN,
    CHAIN_SIDES,
  );

  if kit.is_stand_in() {
    return;
  }

  for spoke in 0..SPOKES {
    let angle = TAU * real(spoke) / real(SPOKES);
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    let turned = crate::math::Frame::IDENTITY.turned_y(-angle);

    kit.within(&turned, |kit| {
      kit.worn(
        &dark_wood(),
        [inner, SPOKE.1, SPOKE.0],
        Vec3::new(inner / 2.0, UNDER + (RIM.1 - SPOKE.1) / 2.0, 0.0),
      );
    });
    kit.bar(
      &iron(),
      out * (RADIUS - RIM.0 / 2.0) + Vec3::Y * rim_top,
      Vec3::Y * (rim_top + GATHER),
      CHAIN,
      CHAIN_SIDES,
    );
  }

  for candle in 0..CANDLES {
    let at = candle_at(candle);

    // The cups are kept at every level that builds the wheel: left out, the dark iron
    // round each candle went and the wheel paled by a sixth.
    kit.turned(
      &iron(),
      &[(CUP * CUP_FOOT, 0.0), (CUP, CUP * CUP_FOOT)],
      CUP_SIDES,
      at,
    );

    if kit.shows(CANDLE.1) {
      taper(kit, at, CANDLE.0, CANDLE.1);
    } else {
      // Too far for wick and flame: the pale stick alone, which is still the
      // brightest thing on the wheel.
      kit.turned(
        &tallow(),
        &[(CANDLE.0, 0.0), (CANDLE.0, CANDLE.1)],
        CUP_SIDES,
        at,
      );
    }
  }
}

/// A cup's foot as a share of its rim's radius, and its height as the same share.
const CUP_FOOT: f64 = 0.5;
