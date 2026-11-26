//! What there is to stand on, and its height. Mirrors `footingAt` and `groundAt` in
//! `renderer/collision.js`.

use world::js_number::max;
use world::wrap::nearest_wrapped_delta;
use world::{BridgeAxis, WorldSampler};

use super::collision::Collision;
use super::footing::Footing;
use super::surface::Surface;
use crate::sea_ice::sea_ice_at;
use crate::water_surface::Sea;

/// How far the top of an ice floe stands above the sea's surface where it lies, in tiles,
/// as heights are kept. Same value as `ICE_TOP` in collision.js.
const ICE_TOP: f64 = 0.003;

/// Ice over more than this share of the water bears weight. Same value as the `> 0.5` in
/// `footingAt`.
const BEARING_ICE: f64 = 0.5;

/// A bridge's tile is named by its corner; its deck is centred this far in, in tiles.
/// Same value as the `+ 0.5`s in `footingAt`.
const TILE_MIDDLE: f64 = 0.5;

/// How far a bridge's deck reaches along its length from the middle of its tile, in
/// tiles: a little into the tiles at either end. Same value as `DECK_HALF_LENGTH` in
/// collision.js.
const DECK_HALF_LENGTH: f64 = 1.2;

impl Collision {
  /// What there is to stand on at a point: the terrain, the top of an ice floe where one
  /// lies over the sea, or a bridge deck where there is one. A floe lies in the surface of
  /// `sea`, so its top is where the tide and the swell have carried that at this moment;
  /// nothing else here asks the sea. A point that is not a finite number has ground of no
  /// height (NaN).
  #[must_use]
  pub fn footing_at(&self, sampler: &WorldSampler<'_>, sea: &Sea, x: f64, y: f64) -> Footing {
    let ts = self.tile_meters;
    let ground = sampler.height_at(x, y);
    // Sea ice bears weight: where a floe lies, the footing is its top. The floe is drawn
    // in the water's surface, so its top is that far above where the surface stands there.
    let floe = ground < self.sea_level
      && sea_ice_at(
        x * ts,
        y * ts,
        self.width_tiles * ts,
        self.height_tiles * ts,
      ) > BEARING_ICE;
    let mut footing = if floe {
      Footing {
        height: self.sea_level + sea.rise_at(x * ts, y * ts) / ts + ICE_TOP,
        surface: Surface::Ice,
      }
    } else {
      Footing {
        height: ground,
        surface: Surface::Ground,
      }
    };

    for bridge in &self.bridges {
      let ox = nearest_wrapped_delta(x, f64::from(bridge.x) + TILE_MIDDLE, self.width_tiles);
      let oy = nearest_wrapped_delta(y, f64::from(bridge.y) + TILE_MIDDLE, self.height_tiles);
      let (along, across) = match bridge.axis {
        BridgeAxis::EastWest => (ox.abs(), oy.abs()),
        BridgeAxis::NorthSouth => (oy.abs(), ox.abs()),
      };

      if along < DECK_HALF_LENGTH && across < self.deck_half_width {
        // Where the ground stands higher than the deck (a bank at a bridge's end), it is
        // the ground that is stood on.
        if bridge.deck_height > footing.height {
          footing.surface = Surface::Deck;
        }

        footing.height = max(footing.height, bridge.deck_height);
      }
    }

    footing
  }

  /// Height to stand at, in tiles above sea level: the height of
  /// [`Collision::footing_at`]. NaN for a point that is not a finite number.
  #[must_use]
  pub fn ground_at(&self, sampler: &WorldSampler<'_>, sea: &Sea, x: f64, y: f64) -> f64 {
    self.footing_at(sampler, sea, x, y).height
  }
}
