//! The trees, boulders and other solid props the avatar cannot walk through. Mirrors
//! `createPropColliders` in `renderer/prop-colliders.js`.

use world::js_number::{element, fround, min};
use world::wrap::wrap_index;
use world::{MAX_PROP_SCALE, World, WorldError};

use crate::rules_error::RulesError;

/// How wide each solid prop is at the ground, as a radius in meters at scale 1, by the
/// start of its model's name. Trees block with their trunks, not their crowns. A prop
/// whose model starts with none of these can be walked through. Same table as `GIRTH` in
/// prop-colliders.js, in its order.
const GIRTH: [(&[&str], f64); 5] = [
  (&["boulder"], 1.05),
  (&["ember_rock"], 0.6),
  (&["haystack"], 1.0),
  (
    &[
      "broadleaf",
      "conifer",
      "acacia",
      "palm",
      "jungle",
      "deadtree",
    ],
    0.32,
  ),
  (&["cactus", "stump"], 0.3),
];

/// The map is looked over no farther than its size over this, either way: half the map.
/// Same value as the `/ 2`s in prop-colliders.js.
const HALVES: f64 = 2.0;

/// One solid prop as prop-colliders.js keeps it in a `Float32Array`: across the map and
/// down it, in tiles, and its radius, in tiles.
type Solid = [f32; 3];

/// The solid props of one world, chunk by chunk.
///
/// The JavaScript reads a chunk's props the first time something asks about it; this reads
/// them all when it is made, so that asking needs nothing but `&self`.
#[derive(Debug, Clone, PartialEq)]
pub struct PropColliders {
  /// Map width, in tiles.
  width_tiles: f64,
  /// Map height, in tiles.
  height_tiles: f64,
  /// Side of one chunk, in tiles.
  chunk_tiles: f64,
  /// Chunks across the map.
  across: f64,
  /// Chunks down the map.
  down: f64,
  /// The widest a solid prop can be at the ground, as a radius in tiles: the widest
  /// girth at the largest scale a prop record can hold. A prop whose middle is farther
  /// than this beyond a reach cannot come within it. `WIDEST / ts` in prop-colliders.js.
  widest: f64,
  /// Every solid prop, chunk after chunk.
  solids: Vec<Solid>,
  /// Where each chunk's props are in `solids`, as first and one past last, in the order
  /// `cy * across + cx`.
  chunks: Vec<(usize, usize)>,
}

/// The radius at the ground of a prop of this model at scale 1, in meters; 0 for a prop
/// that can be walked through.
fn girth_of(model: &str) -> f64 {
  GIRTH
    .iter()
    .find(|(starts, _)| starts.iter().any(|start| model.starts_with(start)))
    .map_or(0.0, |(_, radius)| *radius)
}

/// The widest girth of the table, in meters at scale 1: `Math.max(...)` over `GIRTH` in
/// prop-colliders.js.
fn widest_girth() -> f64 {
  GIRTH
    .iter()
    .map(|(_, radius)| *radius)
    .fold(f64::NEG_INFINITY, f64::max)
}

impl PropColliders {
  /// Reads the solid props of a world.
  ///
  /// # Errors
  ///
  /// [`RulesError::World`] when the map is not a whole number of chunks, the manifest
  /// lists no props for one of them, or a chunk's records run past the prop data. The
  /// JavaScript throws when it first reads such a chunk.
  pub fn new(world: &World) -> Result<Self, RulesError> {
    let manifest = &world.manifest;
    let chunk_tiles = manifest.chunk_tiles;
    let whole = |what, tiles: u32| {
      tiles
        .checked_rem(chunk_tiles)
        .filter(|left_over| *left_over == 0)
        .map(|_| tiles / chunk_tiles)
        .ok_or(WorldError::WrongShape {
          what,
          found: u64::from(tiles),
          expected: u64::from(tiles - tiles.checked_rem(chunk_tiles).unwrap_or(tiles)),
        })
    };
    let across = whole("widthTiles, a whole number of chunks", manifest.width_tiles)?;
    let down = whole(
      "heightTiles, a whole number of chunks",
      manifest.height_tiles,
    )?;
    let girth: Vec<f64> = manifest.models.iter().map(|id| girth_of(id)).collect();
    let (mut solids, mut chunks) = (Vec::new(), Vec::new());

    for cy in 0..down {
      for cx in 0..across {
        let first = solids.len();

        for record in world.chunk_props(cx, cy)? {
          // A model the manifest does not list has no girth: `girth[record.model]` is
          // `undefined` there, the radius is not a number, and the prop is left out.
          let radius = girth.get(usize::from(record.model)).copied().unwrap_or(0.0) * record.scale
            / manifest.tile_size_meters;

          if radius > 0.0 {
            solids.push([
              fround((f64::from(cx) + record.local_x) * f64::from(chunk_tiles)),
              fround((f64::from(cy) + record.local_z) * f64::from(chunk_tiles)),
              fround(radius),
            ]);
          }
        }

        chunks.push((first, solids.len()));
      }
    }

    Ok(Self {
      width_tiles: f64::from(manifest.width_tiles),
      height_tiles: f64::from(manifest.height_tiles),
      chunk_tiles: f64::from(chunk_tiles),
      across: f64::from(across),
      down: f64::from(down),
      widest: widest_girth() * MAX_PROP_SCALE / manifest.tile_size_meters,
      solids,
      chunks,
    })
  }

  /// Whether a point, in tiles, comes within `reach` tiles of the edge of a solid prop.
  /// Coordinates wrap, and a prop is measured to by the nearest way round the map.
  ///
  /// Any reach has an answer: an endless one is within reach of every solid prop there
  /// is, and one that is not a number, like a point that is not a number, is within reach
  /// of none.
  #[must_use]
  pub fn within(&self, x: f64, y: f64, reach: f64) -> bool {
    let px = ((x % self.width_tiles) + self.width_tiles) % self.width_tiles;
    let py = ((y % self.height_tiles) + self.height_tiles) % self.height_tiles;
    // How far a prop's middle may be from the point and still come within reach. Never
    // more than half the map on either axis: a prop farther off than that has a nearer
    // copy the other way round, so looking half the map each way sees every prop there
    // is, and the search ends however long the reach.
    let margin_x = min(reach + self.widest, self.width_tiles / HALVES);
    let margin_y = min(reach + self.widest, self.height_tiles / HALVES);
    let chunk_of = |tile: f64| (tile / self.chunk_tiles).floor();

    // A comparison with a number that is not one is false, which in JavaScript ends each
    // loop before it starts; a counter that is not finite could never be stepped past.
    if !(px.is_finite() && py.is_finite() && margin_x.is_finite() && margin_y.is_finite()) {
      return false;
    }

    let mut cy = chunk_of(py - margin_y);

    while cy <= chunk_of(py + margin_y) {
      let mut cx = chunk_of(px - margin_x);

      while cx <= chunk_of(px + margin_x) {
        let (wrapped_x, wrapped_y) = (wrap_index(cx, self.across), wrap_index(cy, self.down));
        let ox = (cx - wrapped_x) * self.chunk_tiles;
        let oy = (cy - wrapped_y) * self.chunk_tiles;
        let (first, end) =
          element(&self.chunks, wrapped_y * self.across + wrapped_x).unwrap_or((0, 0));

        for [sx, sy, radius] in self.solids.get(first..end).unwrap_or(&[]) {
          let dx = f64::from(*sx) + ox - px;
          let dy = f64::from(*sy) + oy - py;
          let near = f64::from(*radius) + reach;

          if dx * dx + dy * dy < near * near {
            return true;
          }
        }

        cx += 1.0;
      }

      cy += 1.0;
    }

    false
  }
}
