//! Where a coastal settlement's harbour lies in its chunk, with its lighthouse and
//! keeper. Mirrors `harbourSite` in `renderer/harbour-fittings.js`.

use world::{Landmark, Manifest, WorldSampler};

use crate::bystanders::lightkeeper_of;
use crate::chunk_place::ChunkPlace;
use crate::figure_look::{FigureLook, Hat};
use crate::harbour_site::{LIGHTHOUSE_ALONG, LIGHTHOUSE_BACK, harbour_shore, lighthouse_site};

/// Where the keeper takes the air, outside the lighthouse door: across the pier's frame
/// and along it, in meters. Same values as `KEEPER_AT` in harbour-fittings.js.
const KEEPER_AT: [f64; 2] = [14.2, -2.2];

/// The way the keeper faces, in radians, in the pier's frame. Same value as
/// `KEEPER_TURN` in harbour-fittings.js.
pub const KEEPER_TURN: f64 = 0.5;

/// What the keeper wears. Same values as `KEEPER_LOOK` in harbour-fittings.js: tunic
/// `#3f4f6a`, hose `#3a3a40`, cloak `#2a3440`, hair `#9a9a9a`.
pub const KEEPER_LOOK: FigureLook = FigureLook {
  tunic: [0x3f, 0x4f, 0x6a],
  hose: [0x3a, 0x3a, 0x40],
  cloak: [0x2a, 0x34, 0x40],
  hat: Hat::Cap,
  hair: Some([0x9a, 0x9a, 0x9a]),
  skirt: false,
  girth: None,
  height: None,
};

/// A harbour as it is drawn. Mirrors the `HarbourSite` typedef in harbour-fittings.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Harbour {
  /// Where the pier meets the shore, relative to the chunk's corner in meters, at the
  /// pier's own height: 0, mean sea level.
  pub place: ChunkPlace,
  /// How far the pier is turned about the vertical, in radians.
  pub turn: f64,
  /// Where a town's lighthouse stands, in the pier's frame; `None` for a harbour with
  /// none.
  pub lighthouse: Option<ChunkPlace>,
  /// Where its keeper stands, in the pier's frame; `None` with no keeper.
  pub keeper: Option<ChunkPlace>,
}

/// Finds the harbour of a coastal settlement, for the chunk in column `cx` and row `cy`
/// that the landmark is in. `None` if the landmark is no port or has no water near
/// enough. A town with a harbour keeps a light for it, a little way along the shore from
/// the pier, where the ground is above the tide.
pub fn harbour(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
  cx: i32,
  cy: i32,
) -> Option<Harbour> {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let ts = manifest.tile_size_meters;
  let shore = harbour_shore(manifest, sampler, landmark)?;
  let site = lighthouse_site(manifest, sampler, landmark);
  let post = site.and_then(|_| lightkeeper_of(manifest, sampler, landmark));
  let [keeper_across, keeper_along] = KEEPER_AT;

  Some(Harbour {
    place: ChunkPlace {
      x: (shore.x - f64::from(cx) * chunk_tiles) * ts,
      y: 0.0,
      z: (shore.y - f64::from(cy) * chunk_tiles) * ts,
    },
    turn: shore.turn,
    lighthouse: site.map(|site| ChunkPlace {
      x: LIGHTHOUSE_ALONG,
      y: sampler.height_at(site.x, site.y) * ts,
      z: -LIGHTHOUSE_BACK,
    }),
    keeper: post.map(|post| ChunkPlace {
      x: keeper_across,
      y: sampler.height_at(post.x, post.y) * ts,
      z: keeper_along,
    }),
  })
}
