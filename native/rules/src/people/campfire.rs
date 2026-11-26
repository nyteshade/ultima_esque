//! A traveller's campfire: how it flares and gutters, how bright it is, where it burns
//! beside its owner and how far off it is heard. Mirrors
//! `renderer/people/campfire-burn.js`; `campfire.js` itself only builds the camp's shape.

use world::js_number::{cos, max, sin};

/// How bright a well-fed fire's light is at rest, in three.js's units for a point light.
/// Same value as `FIRE_LIGHT` in campfire-burn.js.
pub const FIRE_LIGHT: f64 = 15.0;

/// Colour of the fire's light, as red, green and blue bytes. Same value as
/// `FIRE_LIGHT_COLOR` (`#ff9a4a`).
pub const FIRE_LIGHT_COLOR: [u8; 3] = [0xff, 0x9a, 0x4a];

/// How far the fire's light reaches, in meters. Same value as `FIRE_LIGHT_REACH`.
pub const FIRE_LIGHT_REACH: f64 = 16.0;

/// How fast the fire's light falls off with distance: three.js's `decay`. Same value as
/// `FIRE_LIGHT_DECAY`.
pub const FIRE_LIGHT_DECAY: f64 = 1.7;

/// Colour of the flame. Same value as `FLAME_COLOR` (`#ffb347`).
pub const FLAME_COLOR: [u8; 3] = [0xff, 0xb3, 0x47];

/// How far off a campfire can be heard, in meters. Same value as `EARSHOT`.
pub const EARSHOT: f64 = 14.0;

/// How far in front of its owner a fire burns, in meters. Same value as `FIRE_AHEAD`.
pub const FIRE_AHEAD: f64 = 1.2;

/// A fire flares by up to this share of itself. Same value as `FLARE`.
const FLARE: f64 = 0.18;

/// The two rhythms a fire flares to at once, in radians per second. Same values as
/// `FLARE_RHYTHMS`.
const FLARE_RHYTHMS: [f64; 2] = [11.0, 6.3];

/// How far out of step each fire is with the next in each rhythm, in radians: the next by
/// its owner's own number, which a fire keeps for as long as it burns. Same values as
/// `FLARE_APART`.
const FLARE_APART: [f64; 2] = [3.0, 1.0];

/// How much of itself a fire has burned down by once everyone is abed. Same value as
/// `EMBERS`.
const EMBERS: f64 = 0.6;

/// How much of itself a fire loses in the hardest rain. Same value as `DOUSED`.
const DOUSED: f64 = 0.55;

/// The share of a flame's height that is steady. Same value as `FLAME_STEADY`.
const FLAME_STEADY: f64 = 0.8;

/// The share of a flame's height that goes by how it flares. Same value as `FLAME_LEAPS`.
const FLAME_LEAPS: f64 = 0.4;

/// Says how much a fire is flaring: what its size and light are multiplied by, about 1.
/// `seconds` is time as the frames have counted it; `index` is which fire it is: its
/// owner's own number, never its place in a list, so that a fire flares the same whoever
/// else comes and goes. Mirrors `fireFlare`.
#[must_use]
pub fn fire_flare(seconds: f64, index: f64) -> f64 {
  1.0
    + FLARE
      * sin(seconds * FLARE_RHYTHMS[0] + index * FLARE_APART[0])
      * sin(seconds * FLARE_RHYTHMS[1] + index * FLARE_APART[1])
}

/// Says how well a fire is burning, as the share of a full fire, 0–1. It is built up in
/// the evening, burns down to embers while its owner sleeps, and gutters in the rain.
/// `abed` is how much of everyone is abed (`crate::interiors::hours::abed`) and `fall`
/// how hard rain or snow is falling, each 0–1. Mirrors `fireFed`.
#[must_use]
pub fn fire_fed(abed: f64, fall: f64) -> f64 {
  (1.0 - EMBERS * abed) * (1.0 - DOUSED * fall)
}

/// How bright a fire's light is, in three.js's units for a point light, from how much it
/// is flaring ([`fire_flare`]) and how well it is burning ([`fire_fed`]). Mirrors
/// `fireLight`.
#[must_use]
pub fn fire_light(flare: f64, fed: f64) -> f64 {
  FIRE_LIGHT * flare * fed
}

/// How large a fire's flame is, as shares of the model's width, height and depth.
/// Mirrors `flameSize`.
#[must_use]
pub fn flame_size(flare: f64, fed: f64) -> [f64; 3] {
  [
    flare * fed,
    (FLAME_STEADY + FLAME_LEAPS * flare) * fed,
    flare * fed,
  ]
}

/// Says where a camper's fire burns, in meters east and south: in front of the camper,
/// who sits at `x` east and `z` south and faces `turn` radians. Mirrors `firePlace`.
#[must_use]
pub fn fire_place(x: f64, z: f64, turn: f64) -> [f64; 2] {
  [x + sin(turn) * FIRE_AHEAD, z + cos(turn) * FIRE_AHEAD]
}

/// How loud a burning fire is from `away` meters off: from 1 beside it to 0 at
/// [`EARSHOT`]. Mirrors `fireHeard`.
#[must_use]
pub fn fire_heard(away: f64) -> f64 {
  max(0.0, 1.0 - away / EARSHOT)
}
