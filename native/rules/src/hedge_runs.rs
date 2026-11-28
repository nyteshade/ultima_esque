//! The hedges drawn in one chunk: which stretches there are, where each lies, how tall it
//! has grown and how dark its leaf is. Mirrors `renderer/hedge-runs.js`. Where they run
//! is `hedge_rule::hedges_at`, which collision asks too.

use std::f64::consts::PI;

use world::js_number::{TWO_POW_32, round, to_int32};
use world::rng::hash_ints;
use world::{Manifest, WorldSampler};

use crate::hedge_rule::hedges_at;
use crate::terrain_index::{is_terrain, terrain_index};

/// How thick a hedge is, in meters. Same value as `HEDGE_THICK` in hedge-runs.js.
pub const HEDGE_THICK: f64 = 1.3;

/// How far a hedge's foot is sunk into the ground, in meters, so none floats on a slope.
/// Same value as `HEDGE_SINK` in hedge-runs.js.
pub const HEDGE_SINK: f64 = 0.1;

/// The lowest a hedge is clipped, in meters: a laid and trimmed field hedgerow in
/// northern Europe stands 1.5 to 2.5 m. Same value as `HEDGE_LOW` in hedge-runs.js.
pub const HEDGE_LOW: f64 = 1.5;

/// How much taller than that the tallest hedge stands, in meters. Same value as
/// `HEDGE_GROWTH` in hedge-runs.js.
pub const HEDGE_GROWTH: f64 = 1.0;

/// How bright the lowest hedge's leaf is. Same value as `HEDGE_SHADE` in hedge-runs.js.
pub const HEDGE_SHADE: f64 = 0.85;

/// How much brighter each meter of height makes it. Same value as
/// `HEDGE_SHADE_PER_METER` in hedge-runs.js.
pub const HEDGE_SHADE_PER_METER: f64 = 0.3;

/// Salt that makes the height hash differ from every other use of the tile hash. Same
/// value as `HEIGHT_SALT` in hedge-runs.js.
const HEIGHT_SALT: i32 = 5503;

/// A stretch's place is hashed in half tiles, so the stretch on a west edge and the one
/// on a north edge of the same tile differ. Same value as the `* 2`s in `hedgeRuns`.
const HALVES: f64 = 2.0;

/// From a tile's corner to its middle, in tiles: a stretch lies along the middle of an
/// edge, and a tile is farmland by its middle. Same value as the `0.5`s in `hedgeRuns`.
const TILE_MIDDLE: f64 = 0.5;

/// How far a stretch along a west edge is turned, in radians: a quarter turn. Same value
/// as `Math.PI / 2` in `hedgeRuns`.
const QUARTER_TURN: f64 = PI / 2.0;

/// The catalog ID of the terrain hedges divide.
const FARMLAND: &str = "farmland";

/// One stretch of hedge as it is drawn. Mirrors the `HedgeRun` typedef in hedge-runs.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HedgeRun {
  /// Middle of the stretch, east of the chunk's corner, in meters.
  pub x: f64,
  /// Height of its foot, in meters.
  pub y: f64,
  /// Middle of the stretch, south of the chunk's corner, in meters.
  pub z: f64,
  /// How far it is turned about the vertical, in radians: 0 for a stretch lying east to
  /// west along a tile's north edge, a quarter turn for one lying north to south along a
  /// west edge.
  pub turn: f64,
  /// How long it is, in meters: one tile.
  pub length: f64,
  /// How tall it is, in meters.
  pub tall: f64,
  /// How thick it is, in meters.
  pub thick: f64,
  /// What its leaf colour is multiplied by.
  pub shade: f64,
}

/// One stretch whose middle is at `tx`, `ty`, in tiles, on the map.
fn run(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  corner: (f64, f64),
  tx: f64,
  ty: f64,
  turn: f64,
) -> HedgeRun {
  let ts = manifest.tile_size_meters;
  let hash = hash_ints(&[
    to_int32(round(tx * HALVES)),
    to_int32(round(ty * HALVES)),
    HEIGHT_SALT,
  ]);
  let tall = HEDGE_LOW + HEDGE_GROWTH * (f64::from(hash) / TWO_POW_32);

  HedgeRun {
    x: (tx - corner.0) * ts,
    y: sampler.height_at(tx, ty) * ts - HEDGE_SINK,
    z: (ty - corner.1) * ts,
    turn,
    length: ts,
    tall,
    thick: HEDGE_THICK,
    shade: HEDGE_SHADE + HEDGE_SHADE_PER_METER * (tall - HEDGE_LOW),
  }
}

/// Lists the stretches of hedge that divide the fields inside the chunk in column `cx`
/// and row `cy`, row by row and tile by tile, a tile's west edge before its north. None
/// if the chunk has no fields.
///
/// Give the chunk's own column and row, from 0 up to the number of chunks across and
/// down: a hedge's height and its gates are settled by its tile's own number, so a copy
/// of the map drawn beyond its edge is these same stretches moved, not another chunk.
pub fn hedge_runs(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  cx: i32,
  cy: i32,
) -> Vec<HedgeRun> {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let farm = terrain_index(manifest, FARMLAND);
  let tilled = |tx: f64, ty: f64| is_terrain(sampler, tx + TILE_MIDDLE, ty + TILE_MIDDLE, farm);
  let corner = (f64::from(cx) * chunk_tiles, f64::from(cy) * chunk_tiles);
  let mut runs = Vec::new();

  for row in 0..manifest.chunk_tiles {
    for column in 0..manifest.chunk_tiles {
      let tx = corner.0 + f64::from(column);
      let ty = corner.1 + f64::from(row);
      let hedges = hedges_at(tilled, tx, ty);

      if hedges.west {
        runs.push(run(
          manifest,
          sampler,
          corner,
          tx,
          ty + TILE_MIDDLE,
          QUARTER_TURN,
        ));
      }

      if hedges.north {
        runs.push(run(manifest, sampler, corner, tx + TILE_MIDDLE, ty, 0.0));
      }
    }
  }

  runs
}
