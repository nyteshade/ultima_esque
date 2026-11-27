//! An iron brazier with a fire in it.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::lump;

use super::super::kit::Kit;
use super::super::palette::iron;
use super::super::piece_extent::{BRAZIER_HEIGHT, BRAZIER_RADIUS};

/// Colour of the brazier's light. Same value as in
/// `renderer/interiors/furniture/brazier.js`.
const LIGHT: [u8; 3] = [0xff, 0xb0, 0x66];

/// Strength of the brazier's light. Same value as in brazier.js.
const LIGHT_POWER: f64 = 6.0;

/// Colour of glowing coals: a deep orange-red.
const EMBER: [u8; 3] = [0xe0, 0x4a, 0x1a];

/// Height of the bowl's rim, in metres. Same value as the top of the bowl in brazier.js,
/// near enough.
const RIM: f64 = 0.98;

/// Depth of the bowl, in metres. Same value as in brazier.js.
const BOWL: f64 = 0.2;

/// Thickness of the bowl's iron, in metres.
const WALL: f64 = 0.015;

/// Sides of the bowl up close.
const SIDES: usize = 14;

/// Legs of the brazier: three stand steady on a flagged floor.
const LEGS: usize = 3;

/// Radius the legs' feet stand at, as a share of the bowl's radius.
const FOOT_SHARE: f64 = 0.85;

/// Radius the legs meet the bowl at, as a share of the bowl's radius. Same proportion
/// as the bowl's foot in brazier.js.
const NECK_SHARE: f64 = 0.46;

/// Radius of a leg's iron, in metres.
const LEG_RADIUS: f64 = 0.014;

/// Sides of a leg up close.
const LEG_SIDES: usize = 5;

/// Height of the ring that braces the legs, in metres.
const BRACE_HEIGHT: f64 = 0.35;

/// How many coals are heaped in the bowl up close.
const COALS: usize = 7;

/// Radius of a coal, in metres.
const COAL: f64 = 0.05;

/// Radius of the main flame's belly, in metres. Same value as the flame in brazier.js.
const FLAME_RADIUS: f64 = 0.12;

/// An iron bowl of burning coals on three legs.
pub(in crate::furniture) fn brazier(kit: &mut Kit) {
  kit.light(LIGHT, LIGHT_POWER, Vec3::Y * BRAZIER_HEIGHT);

  if kit.is_stand_in() {
    kit.block(&iron(), [BRAZIER_RADIUS, RIM, BRAZIER_RADIUS], Vec3::ZERO);

    return;
  }

  let foot = RIM - BOWL;
  let neck = BRAZIER_RADIUS * NECK_SHARE;
  let bowl = [
    (neck, foot),
    (BRAZIER_RADIUS, RIM),
    (BRAZIER_RADIUS - WALL, RIM),
    (neck, foot + WALL * 2.0),
    (0.0, foot + WALL * 2.0),
  ];

  kit.turned(&iron(), &bowl, SIDES, Vec3::ZERO);

  for leg in 0..LEGS {
    let angle = TAU * real(leg) / real(LEGS);
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    let next = TAU * real(leg + 1) / real(LEGS);
    let brace = |angle: f64| {
      let share = BRACE_HEIGHT / foot;
      let reach = BRAZIER_RADIUS * (FOOT_SHARE + (NECK_SHARE - FOOT_SHARE) * share);

      Vec3::new(angle.cos() * reach, BRACE_HEIGHT, angle.sin() * reach)
    };

    kit.leg(
      &iron(),
      out * (BRAZIER_RADIUS * FOOT_SHARE),
      out * neck + Vec3::Y * (foot + WALL),
      (LEG_RADIUS, LEG_RADIUS),
      LEG_SIDES,
    );

    if kit.shows(LEG_RADIUS * 2.0) {
      kit.rod(
        &iron(),
        brace(angle),
        brace(next),
        (LEG_RADIUS * BRACE, LEG_RADIUS * BRACE),
        LEG_SIDES,
      );
    }
  }

  let coals = Paint::new(EMBER, Surface::Glow);
  let bed = RIM - COAL;

  if kit.shows(COAL) {
    for coal in 0..COALS {
      let angle = TAU * real(coal) / real(COALS - 1);
      let reach = if coal == 0 {
        0.0
      } else {
        BRAZIER_RADIUS * COAL_RING
      };
      let at = Vec3::new(angle.cos() * reach, bed, angle.sin() * reach);

      kit.solid(
        lump(
          COAL,
          kit.detail.cuts(COAL_CUTS),
          COAL_LUMPS,
          COAL_SEED + crate::number::index(coal),
        )
        .moved(at),
        &coals.toned(if coal % 2 == 0 { 1.0 } else { DULL_COAL }),
        Shading::Flat,
      );
    }
  } else {
    // The heap as one bed, of the tone its live and ashed coals blur to: every other
    // coal is ashed over.
    let ashed = real(COALS / 2);
    let mean = (real(COALS) - ashed + ashed * DULL_COAL) / real(COALS);

    kit.block(
      &coals.toned(mean),
      [BRAZIER_RADIUS, COAL, BRAZIER_RADIUS],
      Vec3::Y * (bed - COAL / 2.0),
    );
  }

  kit.flame(Vec3::Y * bed, FLAME_RADIUS, BRAZIER_HEIGHT - bed);

  // The lesser flames are kept at every level that builds the brazier: left out, a
  // third of the fire went and the brazier darkened by a fifth.
  for (east, south, size) in LESSER_FLAMES {
    kit.flame(
      Vec3::new(FLAME_RADIUS * east, bed, FLAME_RADIUS * south),
      FLAME_RADIUS * size,
      (BRAZIER_HEIGHT - bed) * size,
    );
  }
}

/// Radius of the ring the coals lie in, as a share of the bowl's radius.
const COAL_RING: f64 = 0.55;

/// How lumpy a coal is, as a share of its radius.
const COAL_LUMPS: f64 = 0.3;

/// The first seed of the coals' lumps; each coal takes the next. Any fixed number serves.
const COAL_SEED: u32 = 300;

/// How bright a coal that has ashed over is beside a live one.
const DULL_COAL: f64 = 0.35;

/// How thick the ring that braces the legs is beside a leg.
const BRACE: f64 = 0.7;

/// The two lesser flames beside the main one: how far east and south of the middle each
/// stands, in radii of the main flame, and its size beside the main flame's.
const LESSER_FLAMES: [(f64, f64, f64); 2] = [(0.8, 0.25, 0.6), (-0.7, -0.4, 0.5)];

/// How many times the lump's ball is cut finer up close: once, 80 faces.
const COAL_CUTS: u32 = 1;
