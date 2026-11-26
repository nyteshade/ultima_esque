//! Where one prop stands and what colour its solid part is. Mirrors `propInstance` in
//! `renderer/prop-instances.js`.

use std::f64::consts::PI;

use world::js_number::{max, min};
use world::{Manifest, PropRecord, WorldSampler};

use crate::color::Rgb;
use crate::terrain_index::{is_terrain, terrain_index};

/// How much a dusting of snow lightens whatever it lies on. Same value as `FROSTED` in
/// prop-instances.js.
pub const FROSTED: f64 = 1.75;

/// How far a prop's foot is sunk into the ground, in meters, so none floats on a slope.
/// Same value as `PROP_SINK` in prop-instances.js.
pub const PROP_SINK: f64 = 0.05;

/// Depth below mean sea level, in meters, at which what lies on the seabed has lost all
/// the light it is going to lose. Same value as `FULLY_SUNK` in prop-instances.js.
pub const FULLY_SUNK: f64 = 9.0;

/// How much of its red, green and blue a prop at that depth has lost: red goes first.
/// Same values as `SUNK_LOSS` in prop-instances.js.
const SUNK_LOSS: Rgb = [0.8, 0.62, 0.45];

/// A solid prop's green and blue against its red, a slightly cool grey. Same values as
/// `SOLID_CAST` in prop-instances.js.
const SOLID_CAST: Rgb = [1.0, 1.03, 1.07];

/// A model's solid part casts a shadow when the sphere round it is wider than this, in
/// meters at scale 1. Same value as `SOLID_SHADOW_FROM` in prop-instances.js.
pub const SOLID_SHADOW_FROM: f64 = 0.9;

/// A model's foliage casts a shadow when the sphere round it is wider than this, in
/// meters at scale 1. Same value as `LEAF_SHADOW_FROM` in prop-instances.js.
pub const LEAF_SHADOW_FROM: f64 = 1.2;

/// Halves of a turn in a whole one. Same value as the `* 2` in `propInstance`.
const HALF_TURNS: f64 = 2.0;

/// The catalog ID of the terrain that dusts what lies on it.
const SNOW: &str = "snow";

/// One prop as it is drawn. Mirrors the `PropInstance` typedef in prop-instances.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropInstance {
  /// East of the chunk's corner, in meters.
  pub x: f64,
  /// Height of its foot, in meters.
  pub y: f64,
  /// South of the chunk's corner, in meters.
  pub z: f64,
  /// How far it is turned about the vertical, in radians.
  pub turn: f64,
  /// Its size, as a multiple of the model's.
  pub scale: f64,
  /// What the red, green and blue of its solid part are multiplied by.
  pub tint: Rgb,
}

/// The number the grids hold for snow, to hand to [`prop_instance`]: worked out once for
/// a chunk, not once for each prop. `None` for a world with no snow.
pub fn snow_terrain(manifest: &Manifest) -> Option<usize> {
  terrain_index(manifest, SNOW)
}

/// Says where one prop stands in the chunk in column `cx` and row `cy`, and what colour
/// its solid part is. `snow` is what [`snow_terrain`] says of the world, and `leafy` is
/// true if the prop's model has foliage: whatever has none and lies out in the snow, a
/// boulder or a fallen log, is dusted with it. Whatever lies on the seabed is dim and
/// blue, since light fails with depth.
pub fn prop_instance(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  snow: Option<usize>,
  cx: i32,
  cy: i32,
  record: &PropRecord,
  leafy: bool,
) -> PropInstance {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let ts = manifest.tile_size_meters;
  let span = chunk_tiles * ts;
  let tx = (f64::from(cx) + record.local_x) * chunk_tiles;
  let ty = (f64::from(cy) + record.local_z) * chunk_tiles;
  let ground = sampler.height_at(tx, ty) * ts;
  let sunk = min(1.0, max(0.0, -ground / FULLY_SUNK));
  let frost = if !leafy && is_terrain(sampler, tx, ty, snow) {
    FROSTED
  } else {
    1.0
  };
  let [lost_red, lost_green, lost_blue] = SUNK_LOSS;
  let [_, cast_green, cast_blue] = SOLID_CAST;

  PropInstance {
    x: record.local_x * span,
    y: ground - PROP_SINK,
    z: record.local_z * span,
    turn: record.rotation * PI * HALF_TURNS,
    scale: record.scale,
    tint: [
      record.tint * (1.0 - lost_red * sunk) * frost,
      record.tint * (1.0 - lost_green * sunk) * frost * cast_green,
      record.tint * (1.0 - lost_blue * sunk) * frost * cast_blue,
    ],
  }
}
