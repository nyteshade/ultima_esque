//! A stalagmite.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{lathe, scatter};

use super::super::kit::Kit;
use super::super::palette::stone_of;
use super::super::piece_extent::{STALAGMITE_HEIGHT, STALAGMITE_RADIUS};

/// Colour of flowstone. Same value as the stalagmite in
/// `renderer/interiors/furniture/stalagmite.js`.
const FLOWSTONE: [u8; 3] = [0x6f, 0x6a, 0x62];

/// The stalagmite's outline as (share of its radius, share of its height): a spreading
/// foot, then swelling and necking where the drip slowed and quickened, up to a blunt
/// tip.
const OUTLINE: [(f64, f64); 11] = [
  (0.96, 0.0),
  (0.8, 0.07),
  (0.72, 0.16),
  (0.6, 0.2),
  (0.56, 0.34),
  (0.42, 0.4),
  (0.4, 0.55),
  (0.27, 0.62),
  (0.24, 0.78),
  (0.12, 0.9),
  (0.0, 1.0),
];

/// Sides of the stalagmite up close.
const SIDES: usize = 14;

/// How far the surface is pushed in here and there, as a share of its radius. Only ever
/// inward, so it keeps to its room. Same value as `rough` in stalagmite.js.
const RUNNELS: f64 = 0.1;

/// The seed the runnels come from. Any fixed number serves.
const SEED: u32 = 808;

/// A stalagmite: a ringed, runnelled spire of flowstone.
pub(in crate::furniture) fn stalagmite(kit: &mut Kit) {
  let stone = stone_of(FLOWSTONE);

  if kit.is_stand_in() {
    kit.solid(
      lathe(
        &[(STALAGMITE_RADIUS, 0.0), (0.0, STALAGMITE_HEIGHT)],
        STAND_IN_SIDES,
      ),
      &stone,
      Shading::Soft,
    );

    return;
  }

  let profile: Vec<(f64, f64)> = OUTLINE
    .iter()
    .map(|&(out, up)| (out * STALAGMITE_RADIUS, up * STALAGMITE_HEIGHT))
    .collect();
  let spire = lathe(&profile, kit.round_sides(SIDES, STALAGMITE_RADIUS)).bent(|point| {
    let inward = 1.0 - RUNNELS * (1.0 + scatter(Vec3::new(point.x, 0.0, point.z), SEED)) / 2.0;

    Vec3::new(point.x * inward, point.y, point.z * inward)
  });

  kit.solid(spire, &stone, Shading::Round);
}

/// Sides of the cone that stands in for a stalagmite on the horizon.
const STAND_IN_SIDES: usize = 4;
