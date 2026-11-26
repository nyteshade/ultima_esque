//! The bridges that lie inside one chunk. Mirrors `bridgeSites` in
//! `renderer/chunk-fixture-sites.js`.

use std::f64::consts::PI;

use world::{BridgeAxis, Manifest};

use crate::chunk_place::{ChunkPlace, chunk_place, in_chunk};

/// How far a bridge is turned when it runs north to south, in radians: a quarter turn.
/// Same value as `BRIDGE_ACROSS` in chunk-fixture-sites.js.
const BRIDGE_ACROSS: f64 = PI / 2.0;

/// From a tile's corner to its middle, in tiles: a bridge lies over the middle of its
/// tile. Same value as `TILE_MIDDLE` in chunk-fixture-sites.js.
const TILE_MIDDLE: f64 = 0.5;

/// One bridge as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BridgeSite {
  /// The middle of the deck's top, relative to the chunk's corner.
  pub place: ChunkPlace,
  /// How far the deck is turned about the vertical, in radians: none for one running east
  /// to west, a quarter turn for north to south.
  pub turn: f64,
}

/// Lists the bridges that lie inside the chunk in column `cx` and row `cy`, in the
/// manifest's order.
pub fn bridge_sites(manifest: &Manifest, cx: i32, cy: i32) -> Vec<BridgeSite> {
  manifest
    .bridges
    .iter()
    .filter(|bridge| in_chunk(manifest, cx, cy, f64::from(bridge.x), f64::from(bridge.y)))
    .map(|bridge| BridgeSite {
      place: chunk_place(
        manifest,
        cx,
        cy,
        f64::from(bridge.x) + TILE_MIDDLE,
        f64::from(bridge.y) + TILE_MIDDLE,
        bridge.deck_height,
      ),
      turn: match bridge.axis {
        BridgeAxis::NorthSouth => BRIDGE_ACROSS,
        BridgeAxis::EastWest => 0.0,
      },
    })
    .collect()
}
