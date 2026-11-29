//! The lantern at the avatar's belt: where its light is, how strong it is for how much it
//! is needed, and how its flame flickers. Mirrors `renderer/lantern-light.js`, by which
//! `renderer/lantern.js` makes the light.

use world::js_number::sin;

/// How bright the lantern is when it is needed most. Same value as `LANTERN_FULL` in
/// lantern-light.js.
pub const LANTERN_FULL: f64 = 20.0;

/// Colour of the lantern's flame, as red, green and blue bytes. Same value as
/// `LANTERN_COLOR` (`#ffcf8a`).
pub const LANTERN_COLOR: [u8; 3] = [0xff, 0xcf, 0x8a];

/// How far the lantern's light reaches, in meters. Same value as `LANTERN_REACH`.
pub const LANTERN_REACH: f64 = 30.0;

/// How fast the lantern's light falls off with distance: the power of the distance it
/// falls by, as a three.js `PointLight` means it. Same value as `LANTERN_DECAY`.
pub const LANTERN_DECAY: f64 = 1.6;

/// How far above the avatar's feet the lantern hangs, in meters. Same value as
/// `LANTERN_HEIGHT`.
pub const LANTERN_HEIGHT: f64 = 1.1;

/// Where a townsperson's lantern hangs, in meters right, up and forward of their feet, in
/// their own frame: the off hand, as `renderer/interiors/townsfolk.js` sets it. Same
/// values as the `lantern.position.set` there.
pub const CARRIED_AT: [f64; 3] = [0.31, 0.72, 0.16];

/// How strong a townsperson's lantern is, as three.js counts a light: a hand lantern, not
/// the traveller's own (which is [`LANTERN_FULL`]), so that the pool round a passer-by is
/// as bright as the pool under a lit window and no brighter than a street lamp's.
pub const CARRIED_POWER: f64 = 6.0;

/// How far a townsperson's lantern reaches, in meters: across the lane they walk down.
pub const CARRIED_REACH: f64 = 5.0;

/// How a townsperson's lantern falls off with distance: the inverse square, as every other
/// lamp's does.
pub const CARRIED_DECAY: f64 = 2.0;

/// The flame is brighter and dimmer by up to this share of itself. Same value as
/// `FLICKER`.
pub const FLICKER: f64 = 0.07;

/// The flicker is two slow waves multiplied together, so it never quite repeats: how fast
/// each runs, in radians a millisecond. Same values as `FLICKER_RATES`.
pub const FLICKER_RATES: [f64; 2] = [0.013, 0.0071];

/// Where the lantern's light is, in meters east, up and south, for the avatar's feet at
/// `feet`. Mirrors `lanternPlace`.
#[must_use]
pub fn lantern_place([x, y, z]: [f64; 3]) -> [f64; 3] {
  [x, y + LANTERN_HEIGHT, z]
}

/// How bright the lantern is at a moment: `need` is how much the light is needed, 0–1, and
/// `now` the time in milliseconds. [`LANTERN_FULL`] when it is needed most, give or take
/// the flicker. Mirrors `lanternStrength`. It goes through `Math.sin`, so an answer can
/// differ from JavaScript's in the last place.
#[must_use]
pub fn lantern_strength(need: f64, now: f64) -> f64 {
  let [first, second] = FLICKER_RATES;

  LANTERN_FULL * need * (1.0 + FLICKER * sin(now * first) * sin(now * second))
}
