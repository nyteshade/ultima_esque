//! What the rings on the water need to know of the avatar.

use crate::avatar::AvatarState;

/// Water shallower than this, in meters, is not waded in: the feet are on the beach. Same
/// value as `WADING_FROM` in swimmer-rings.js.
pub const WADING_FROM: f64 = 0.15;

/// The avatar as the rule of its rings sees it: the `Swimmer` of swimmer-rings.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swimmer {
  /// Current speed, in tiles per second.
  pub speed: f64,
  /// True while flying.
  pub flying: bool,
  /// True while afloat, out of its depth.
  pub swimming: bool,
  /// True while its head is under the sea.
  pub submerged: bool,
}

impl From<&AvatarState> for Swimmer {
  fn from(avatar: &AvatarState) -> Self {
    Self {
      speed: avatar.speed,
      flying: avatar.flying,
      swimming: avatar.swimming,
      submerged: avatar.submerged,
    }
  }
}

/// Says whether the avatar is in the water's surface: swimming at it or wading through
/// the shallows, and not standing on a bridge or a floe over it. `ground` is the height
/// of the ground under it, `footing` the height of what there is to stand on there and
/// `sea` the height of the sea's surface where the avatar is (mean sea level and how far the
/// tide and the swell stand above it there, `Sea::rise_at`), all in meters.
#[must_use]
pub fn is_wading(avatar: &Swimmer, ground: f64, footing: f64, sea: f64) -> bool {
  !avatar.flying && !avatar.submerged && ground < sea - WADING_FROM && footing < sea
}
