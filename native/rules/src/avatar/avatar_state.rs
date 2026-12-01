//! Where the avatar is and what it is doing.

use super::avatar_world::AvatarWorld;
use super::notice::Notice;

/// How long a notice such as "can't land here" stays up, in seconds. Same value as
/// `NOTICE_SECONDS` in avatar.js.
pub(super) const NOTICE_SECONDS: f64 = 2.0;

/// The avatar between two frames: `state` in avatar.js, and the six values `createAvatar`
/// keeps beside it (`heading`, `dive`, `grade`, `noticeLeft`, `riseBefore`, `borneBefore`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvatarState {
  /// Position across the map, in tiles. Not wrapped.
  pub x: f64,
  /// Position down the map, in tiles. Not wrapped.
  pub y: f64,
  /// Height of the avatar's feet, in meters above sea level.
  pub altitude: f64,
  /// Current speed, in tiles per second.
  pub speed: f64,
  /// True while flying.
  pub flying: bool,
  /// True while the avatar is afloat, out of its depth.
  pub swimming: bool,
  /// True while the avatar's head is under the sea.
  pub submerged: bool,
  /// Short message for the HUD.
  pub notice: Notice,
  /// Which way the avatar faces, in radians about the vertical: 0 faces south (+y), a
  /// quarter turn faces east (+x).
  pub heading: f64,
  /// How far below the surface a swimmer has dived, in meters.
  pub(super) dive: f64,
  /// How much the slope underfoot speeds or slows walking: 1 on the level.
  pub(super) grade: f64,
  /// How long the notice stays up, in seconds. Runs below zero once it is down.
  pub(super) notice_left: f64,
  /// How far the sea's surface stood above mean sea level where the avatar was after its
  /// last frame, in meters.
  pub(super) rise_before: f64,
  /// Whether the water bore the avatar after its last frame: afloat clear of the bed, or
  /// on a floe.
  pub(super) borne_before: bool,
}

impl AvatarState {
  /// The avatar set down at a place, in tiles: standing still on the ground there, facing
  /// south. Mirrors the starting `state` of `createAvatar`.
  #[must_use]
  pub fn standing_at(world: &AvatarWorld<'_>, x: f64, y: f64) -> Self {
    let tile = world.manifest.tile_size_meters;

    Self {
      x,
      y,
      altitude: world.collision.ground_at(world.sampler, &world.sea, x, y) * tile,
      speed: 0.0,
      flying: false,
      swimming: false,
      submerged: false,
      notice: Notice::None,
      heading: 0.0,
      dive: 0.0,
      grade: 1.0,
      notice_left: 0.0,
      rise_before: world.sea.rise_at(x * tile, y * tile),
      borne_before: false,
    }
  }

  /// Starts flying. Mirrors `takeOff`.
  pub fn take_off(&mut self) {
    self.flying = true;
  }

  /// Flies on and says it cannot land here, for a landing refused by what stands below
  /// (a trunk, a roof), which only the caller can see.
  pub fn refuse_landing(&mut self) {
    self.notice = Notice::CannotLandHere;
    self.notice_left = NOTICE_SECONDS;
  }

  /// Returns to the ground, if the avatar is flying and the ground below can be stood
  /// on; over ground that cannot, it flies on and says so. Mirrors `land`.
  pub fn land(&mut self, world: &AvatarWorld<'_>) {
    if !self.flying {
      return;
    }

    if world.collision.blocked(world.sampler, self.x, self.y) {
      self.notice = Notice::CannotLandHere;
      self.notice_left = NOTICE_SECONDS;

      return;
    }

    self.flying = false;
  }
}
