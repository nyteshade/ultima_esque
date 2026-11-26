//! Whoever walks the land, as the solid things on it meet them.

/// How close the middle of the avatar may come to something solid, in meters. Same value
/// as `SHOULDER` in collision.js: half the width of the figure across its shoulders with
/// its arms at its sides, so it stands against a trunk without sinking into it.
const AVATAR_RADIUS: f64 = 0.3;

/// How tall the avatar stands, in meters: the figure `rules::character` poses, which the
/// doors of `models::BuildingPlan` are cut a head taller than.
const AVATAR_HEIGHT: f64 = 1.75;

/// The height of the avatar's knee, in meters: 0.285 of its height, the share the lower
/// leg takes of a standing adult (Drillis and Contini's body segment lengths), which of
/// 1.75 m is 0.50 m. A doorstep, a kerb or a fallen stone lower than this is stepped
/// over without breaking stride.
const AVATAR_KNEE: f64 = 0.5;

/// A walker as the solid things on the land meet it: a round column from its knees to the
/// top of its head. What ends below its knees it steps over, and what begins above its
/// head it walks under.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
  /// How close its middle may come to something solid, in meters.
  pub radius: f64,
  /// How high it lifts its feet, in meters above them.
  pub knee: f64,
  /// How tall it stands, in meters.
  pub height: f64,
}

impl Walker {
  /// The player's avatar.
  pub const AVATAR: Self = Self {
    radius: AVATAR_RADIUS,
    knee: AVATAR_KNEE,
    height: AVATAR_HEIGHT,
  };
}
