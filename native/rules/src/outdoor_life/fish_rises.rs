//! The rising of fish on any water near the avatar. Mirrors `createFishRises` and
//! `fishCanRise` in `renderer/outdoor-life-rule.js`.

use crate::frame_step::frame_length;

/// How long before the first fish rises, in seconds of a still midday. Same value as
/// `FIRST_RISE` in outdoor-life-rule.js.
const FIRST_RISE: f64 = 3.0;

/// Fish rise faster as the light goes: the wait runs down at this less the daylight, so
/// nearly three times as fast in the dark as at noon. Same value as `RISE_IN_THE_DARK`.
const RISE_IN_THE_DARK: f64 = 1.4;

/// How much of the rising a full wind stops. Same value as `WIND_ON_RISES`.
const WIND_ON_RISES: f64 = 0.7;

/// How far from the avatar a fish may rise, east and south, in meters. Same value as
/// `RISE_REACH`.
const RISE_REACH: f64 = 16.0;

/// A draw from 0 to 1 is spread from -1 to 1 by doubling it and taking one away. Same
/// values as `random() * 2 - 1`.
const DRAW_SPAN: f64 = 2.0;

/// The soonest the next fish rises, in seconds of a still midday. Same value as
/// `SOONEST_RISE`.
const SOONEST_RISE: f64 = 2.0;

/// How much longer the wait for the next rise may be, in seconds. Same value as
/// `RISE_GAP`.
const RISE_GAP: f64 = 7.0;

/// Water must be this deep for a fish to rise in it, in meters. Same value as
/// `RISE_DEPTH`.
const RISE_DEPTH: f64 = 0.5;

/// How far across the two rings of a rise grow, in meters. Same values as `RISE_RINGS`.
pub const RISE_RINGS: [f64; 2] = [1.1, 2.3];

/// Says whether a fish can rise at a place: in water deep enough, and not through ice.
/// `ground` is the height of the ground there, `footing` of what there is to stand on
/// there (the ground, or a floe of sea ice) and `sea` of mean sea level, all in meters.
/// Mirrors `fishCanRise`.
#[must_use]
pub fn fish_can_rise(ground: f64, footing: f64, sea: f64) -> bool {
  ground < sea - RISE_DEPTH && footing < sea
}

/// The rising of fish near the avatar: `createFishRises`. They rise most in the calm of
/// morning and evening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishRises {
  /// How long until the next fish rises, in seconds of a still midday.
  rise: f64,
}

impl Default for FishRises {
  fn default() -> Self {
    Self::new()
  }
}

impl FishRises {
  /// No fish has risen yet.
  #[must_use]
  pub fn new() -> Self {
    Self { rise: FIRST_RISE }
  }

  /// Moves on by a frame of `dt` seconds and gives the place a fish tries to rise at
  /// this frame, in meters east and south, if one does. `avatar` is the avatar's place,
  /// in meters east and south; `day` is how much daylight there is and `wind` how hard
  /// the wind blows, each 0–1; `random` is a source of numbers from 0 up to but not 1.
  /// Ask [`fish_can_rise`] whether the fish can; if so it leaves a ring of each of the
  /// [`RISE_RINGS`].
  pub fn step(
    &mut self,
    dt: f64,
    [x, z]: [f64; 2],
    day: f64,
    wind: f64,
    random: &mut impl FnMut() -> f64,
  ) -> Option<[f64; 2]> {
    self.rise -= frame_length(dt) * (RISE_IN_THE_DARK - day) * (1.0 - wind * WIND_ON_RISES);

    // Written as JavaScript's `!(rise <= 0)`: a wait that is not a number rises no fish.
    if self.rise > 0.0 || self.rise.is_nan() {
      return None;
    }

    let fx = x + (random() * DRAW_SPAN - 1.0) * RISE_REACH;
    let fz = z + (random() * DRAW_SPAN - 1.0) * RISE_REACH;

    self.rise = SOONEST_RISE + random() * RISE_GAP;

    Some([fx, fz])
  }
}
