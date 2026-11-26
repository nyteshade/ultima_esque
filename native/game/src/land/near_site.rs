//! One landmark's things as seen from a place on a map that repeats.

use std::sync::Arc;

use super::landmark_site::LandmarkSite;

/// What stands for one landmark, with how far its copy nearest some place is from where
/// the landmark's own places say it is: on a map that repeats, a settlement by the west
/// edge is also just past the east one.
#[derive(Debug, Clone)]
pub struct NearSite {
  /// What stands for the landmark.
  pub site: Arc<LandmarkSite>,
  /// Metres to add to its places, east and south, for the copy that is near.
  pub shift: (f64, f64),
}

impl NearSite {
  /// True when the place (`x`, `z`), in metres on the map, is on ground the landmark has
  /// taken, or within `margin` metres of it.
  #[must_use]
  pub fn built_on(&self, x: f64, z: f64, margin: f64) -> bool {
    let (x, z) = (x - self.shift.0, z - self.shift.1);

    self
      .site
      .claims
      .iter()
      .any(|claim| claim.blocks(x, z, margin))
  }
}
