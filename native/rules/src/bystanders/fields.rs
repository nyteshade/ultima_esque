//! The field tiles round a village. Mirrors `fieldsOf` and `ranked` in bystanders.js.

use world::js_number::{hypot, to_int32};
use world::rng::hash_ints;
use world::{Landmark, Manifest, WorldSampler};

/// How far from a village its fields are looked for, in tiles. Same value as `REACH` in
/// bystanders.js.
pub(crate) const REACH: i32 = 5;

/// Most people a village sends out to its fields. Same value as `HANDS` in bystanders.js.
pub(crate) const HANDS: usize = 3;

/// The kind of settlement that has fields. Same value as the `'village'` in `fieldsOf`.
const FIELD_VILLAGE: &str = "village";

/// The catalog ID of farmland. Same value as the `'farmland'` in `fieldsOf`.
const FARMLAND: &str = "farmland";

/// From a tile's corner to its middle, in tiles. Same value as the `0.5`s in `fieldsOf`.
const TILE_MIDDLE: f64 = 0.5;

/// A field must be farther than this from the village's own tile, in tiles, so nobody
/// works right against the houses: it leaves out that tile and the eight round it. Same
/// value as the `1.6` in `fieldsOf`.
const CLEAR_OF_HOUSES: f64 = 1.6;

/// Salt that makes a field's number differ from every other use of the tile hash. Same
/// value as the `6101` in `fieldsOf`.
const FIELD_SALT: i32 = 6101;

/// One field tile near a village: the `[column, row, key]` of bystanders.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Plot {
  /// Tile column.
  pub(crate) tx: f64,
  /// Tile row.
  pub(crate) ty: f64,
  /// The tile's own number, from the tile hash.
  pub(crate) key: u32,
}

/// Lists the field tiles round a village, never right against its houses, each with a
/// number of its own, row by row. A landmark that is no village has none, and neither
/// has a world whose catalog lists no farmland.
pub(crate) fn fields_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Vec<Plot> {
  let mut plots = Vec::new();

  if landmark.kind != FIELD_VILLAGE {
    return plots;
  }

  // Where JavaScript's `findIndex` answers -1, no terrain index is ever equal to it.
  let Some(farm) = manifest
    .terrains
    .iter()
    .position(|terrain| terrain.id == FARMLAND)
  else {
    return plots;
  };

  for dy in -REACH..=REACH {
    for dx in -REACH..=REACH {
      let tx = landmark.x.floor() + f64::from(dx);
      let ty = landmark.y.floor() + f64::from(dy);
      let terrain = sampler.terrain_at(tx + TILE_MIDDLE, ty + TILE_MIDDLE);

      if terrain.map(usize::from) == Some(farm)
        && hypot(f64::from(dx), f64::from(dy)) > CLEAR_OF_HOUSES
      {
        plots.push(Plot {
          tx,
          ty,
          key: hash_ints(&[to_int32(tx), to_int32(ty), FIELD_SALT]),
        });
      }
    }
  }

  plots
}

/// Puts field tiles in an order fixed by their own numbers, so the same few are chosen
/// each time. Tiles with the same number keep the order they came in, as JavaScript's
/// sort keeps them.
pub(crate) fn ranked(mut plots: Vec<Plot>) -> Vec<Plot> {
  plots.sort_by_key(|plot| plot.key);

  plots
}
