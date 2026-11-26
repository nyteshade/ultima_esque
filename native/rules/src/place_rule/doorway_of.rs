//! Which landmark's entrance the avatar stands at. Mirrors `doorwayOf` in
//! `renderer/place-rule.js`.

use world::js_number::hypot;
use world::wrap::nearest_wrapped_delta;
use world::{Landmark, Manifest};

/// How far beyond a landmark's own girth its entrance reaches, in tiles. Same value as
/// `DOORWAY_REACH` in place-rule.js.
pub const DOORWAY_REACH: f64 = 0.8;

/// Finds the landmark the avatar is standing at the entrance of, out in the world: the
/// first in the manifest's order that `enterable` is true of and that is near enough,
/// measured the nearest way round the map. `x` and `y` are where the avatar is, in
/// tiles, and need not be wrapped. Nothing is entered from the air, so there is none
/// while `flying`.
pub fn doorway_of(
  manifest: &Manifest,
  enterable: impl Fn(&Landmark) -> bool,
  x: f64,
  y: f64,
  flying: bool,
) -> Option<&Landmark> {
  if flying {
    return None;
  }

  manifest.landmarks.iter().find(|landmark| {
    enterable(landmark)
      && hypot(
        nearest_wrapped_delta(landmark.x, x, f64::from(manifest.width_tiles)),
        nearest_wrapped_delta(landmark.y, y, f64::from(manifest.height_tiles)),
      ) < landmark.collision_radius_tiles + DOORWAY_REACH
  })
}
