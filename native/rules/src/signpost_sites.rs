//! Where signposts stand: one at each place where three or more roads meet, with an arm
//! for each way on. Mirrors `renderer/signpost-sites.js`.

use world::js_number::atan2;
use world::{Manifest, WorldSampler};

use crate::terrain_index::{is_terrain, terrain_index};

/// The four ways a road can leave a tile, as steps across and down: east, west, south,
/// north. Same table as `CROSSINGS` in signpost-sites.js.
const CROSSINGS: [(f64, f64); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];

/// The neighbours whose own post would stand too near: west, north and the two to the
/// north-west and north-east. Of two junction tiles side by side, only the first gets
/// the post. Same table as `EARLIER` in signpost-sites.js.
const EARLIER: [(f64, f64); 4] = [(-1.0, 0.0), (0.0, -1.0), (-1.0, -1.0), (1.0, -1.0)];

/// The fewest ways on that make a meeting of roads worth a post. Same value as
/// `WAYS_FOR_A_POST` in signpost-sites.js.
pub const WAYS_FOR_A_POST: usize = 3;

/// How far into its tile a post stands on both axes, in tiles: off the road's middle.
/// Same value as `POST_INTO_TILE` in signpost-sites.js.
pub const POST_INTO_TILE: f64 = 0.82;

/// From a tile's corner to its middle, in tiles: a tile is road by its middle. Same value
/// as the `0.5`s in `signpostSites`.
const TILE_MIDDLE: f64 = 0.5;

/// A road must keep going this many tiles to count as a way on. Same value as the `2 *`s
/// in `signpostSites`.
const KEEPS_GOING: f64 = 2.0;

/// The catalog ID of the terrain signposts stand on.
const ROAD: &str = "road";

/// One signpost as it is drawn. Mirrors the `SignpostSite` typedef in signpost-sites.js.
#[derive(Debug, Clone, PartialEq)]
pub struct SignpostSite {
  /// East of the chunk's corner, in meters.
  pub x: f64,
  /// Height of its foot, in meters.
  pub y: f64,
  /// South of the chunk's corner, in meters.
  pub z: f64,
  /// The heading of each way on, in radians from south turning toward east, in the order
  /// east, west, south, north. One arm points along each.
  pub ways: Vec<f64>,
}

/// The roads of one world, for asking which tiles are road and which ways lead on.
struct Roads<'rule, 'world> {
  /// World lookups.
  sampler: &'rule WorldSampler<'world>,
  /// The number the grids hold for road, if the catalog has it.
  road: Option<usize>,
}

impl Roads<'_, '_> {
  /// True for a tile of road.
  fn on_road(&self, tx: f64, ty: f64) -> bool {
    is_terrain(self.sampler, tx + TILE_MIDDLE, ty + TILE_MIDDLE, self.road)
  }

  /// True if a road leaves the tile by the step `(dx, dy)` and keeps going that way,
  /// straight on or stepping to either side, which rules out the corner tiles of a road
  /// that merely bends.
  fn leads_on(&self, tx: f64, ty: f64, (dx, dy): (f64, f64)) -> bool {
    self.on_road(tx + dx, ty + dy)
      && (self.on_road(tx + KEEPS_GOING * dx, ty + KEEPS_GOING * dy)
        || self.on_road(tx + KEEPS_GOING * dx + dy, ty + KEEPS_GOING * dy + dx)
        || self.on_road(tx + KEEPS_GOING * dx - dy, ty + KEEPS_GOING * dy - dx))
  }

  /// The ways on from a tile, in the order of [`CROSSINGS`].
  fn ways(&self, tx: f64, ty: f64) -> impl Iterator<Item = (f64, f64)> {
    CROSSINGS
      .into_iter()
      .filter(move |&step| self.leads_on(tx, ty, step))
  }
}

/// Finds the signposts that stand inside the chunk in column `cx` and row `cy`, row by
/// row and tile by tile.
pub fn signpost_sites(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  cx: i32,
  cy: i32,
) -> Vec<SignpostSite> {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let ts = manifest.tile_size_meters;
  let corner = (f64::from(cx) * chunk_tiles, f64::from(cy) * chunk_tiles);
  let roads = Roads {
    sampler,
    road: terrain_index(manifest, ROAD),
  };
  let mut sites = Vec::new();

  for row in 0..manifest.chunk_tiles {
    for column in 0..manifest.chunk_tiles {
      let tx = corner.0 + f64::from(column);
      let ty = corner.1 + f64::from(row);

      if !roads.on_road(tx, ty) {
        continue;
      }

      let ways: Vec<f64> = roads.ways(tx, ty).map(|(dx, dy)| atan2(dx, dy)).collect();
      let crowded = EARLIER.iter().any(|&(dx, dy)| {
        roads.on_road(tx + dx, ty + dy) && roads.ways(tx + dx, ty + dy).count() >= WAYS_FOR_A_POST
      });

      if ways.len() >= WAYS_FOR_A_POST && !crowded {
        sites.push(SignpostSite {
          x: (tx + POST_INTO_TILE - corner.0) * ts,
          y: sampler.height_at(tx + POST_INTO_TILE, ty + POST_INTO_TILE) * ts,
          z: (ty + POST_INTO_TILE - corner.1) * ts,
          ways,
        });
      }
    }
  }

  sites
}
