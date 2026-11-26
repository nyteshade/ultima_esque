//! What ground stays dry: ground the sea never reaches, whatever the tide and the swell.
//! One rule for everything that must not stand in the water: the herds, the rabbits, a
//! lighthouse keeper and a miller. Mirrors `renderer/dry-ground.js`.

use crate::tide_height::TIDE_REACH;
use crate::water_surface::swell_most;

/// The highest the sea's surface is ever drawn above mean sea level, in meters: the tide
/// at its height ([`TIDE_REACH`]) with every wave of the swell at its crest at once
/// ([`swell_most`]). `sea_surface_at` never answers more. Mirrors `HIGHEST_SEA`.
#[must_use]
pub fn highest_sea() -> f64 {
  TIDE_REACH + swell_most()
}

/// Says whether ground is dry: higher than the sea's surface is ever drawn. `height` is
/// the height of the ground and `sea_level` the height of mean sea level (the
/// manifest's), both in tiles; `tile_size_meters` is the side of a tile, in meters. False
/// for a height that is not a number. Mirrors `isDryGround`.
///
/// ```
/// use rules::dry_ground::{highest_sea, is_dry_ground};
///
/// // On tiles ten meters across, ground half a tile above the sea is dry and ground
/// // three hundredths of a tile above it is within reach of the tide and the swell.
/// assert!(is_dry_ground(0.5, 0.0, 10.0));
/// assert!(!is_dry_ground(0.03, 0.0, 10.0));
/// assert!(0.03 * 10.0 < highest_sea());
/// ```
#[must_use]
pub fn is_dry_ground(height: f64, sea_level: f64, tile_size_meters: f64) -> bool {
  (height - sea_level) * tile_size_meters > highest_sea()
}
