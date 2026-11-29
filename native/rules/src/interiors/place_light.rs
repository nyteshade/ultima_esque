//! How a place is lit by the hour. Mirrors `renderer/interiors/place-light.js`.
//!
//! The colours are mixed and the lights drawn on the GPU in both versions; these are the
//! figures they are given.

use super::hours::abed;
use world::js_number::{max, min, sin};

/// The colour of lamplight in a window after dark. Same value as `LAMP_GLOW`.
pub const LAMP_GLOW: &str = "#ffc46a";

/// What a window pane looks like by day and by night, seen from the street. Same values
/// as `STREET_PANE`.
pub const STREET_PANE_DAY: &str = "#27384a";
/// See [`STREET_PANE_DAY`].
pub const STREET_PANE_NIGHT: &str = "#3a2c1c";

/// What a window pane looks like by day and by night, seen from inside a room. Same
/// values as `ROOM_PANE`.
pub const ROOM_PANE_DAY: &str = "#dfeaf5";
/// See [`ROOM_PANE_DAY`].
pub const ROOM_PANE_NIGHT: &str = "#0d1422";

/// How brightly a street lamp burns in full dark. Same value as `LAMP_POWER`.
const LAMP_POWER: f64 = 22.0;

/// How much of a street lamp's light wavers. Same value as `LAMP_WAVER`.
const LAMP_WAVER: f64 = 0.07;

/// How fast a street lamp's two wavers run, in radians a second, and how far each lamp
/// is out of step with the next, in radians. Same values as in `streetLamp`.
const LAMP_QUICK: f64 = 8.3;
/// See [`LAMP_QUICK`].
const LAMP_QUICK_STEP: f64 = 2.1;
/// See [`LAMP_QUICK`].
const LAMP_SLOW: f64 = 5.1;

/// How brightly lit windows glow in full dark with everyone up. Same value as
/// `WINDOW_GLOW`.
pub const WINDOW_GLOW: f64 = 1.6;

/// How much of the windows' glow goes with everyone abed. Same value as
/// `WINDOWS_DIMMED_ABED`.
const WINDOWS_DIMMED_ABED: f64 = 0.8;

/// How much of a fire's light goes when it is banked for the night. Same value as
/// `FIRE_BANKED`.
const FIRE_BANKED: f64 = 0.6;

/// How much of the townsfolk's daylight hard rain takes away. Same value as
/// `RAIN_EMPTIES`.
const RAIN_EMPTIES: f64 = 0.95;

/// How much smoke a banked fire still gives. Same value as `SMOKE_BANKED`.
const SMOKE_BANKED: f64 = 0.3;

/// How much more smoke a fire well made up gives. Same value as `SMOKE_MADE_UP`.
const SMOKE_MADE_UP: f64 = 0.7;

/// How bright the daylight through a room's door is at noon under a clear sky. Same
/// value as `DOOR_DAYLIGHT`.
const DOOR_DAYLIGHT: f64 = 9.0;

/// How strong a patch of sun on the floor is at its brightest, 0–1. Same value as
/// `POOL_GLOW`.
const POOL_GLOW: f64 = 0.42;

/// How much sun the sky must let through, 0–1, before it lays a patch on the floor. Same
/// value as `POOL_FROM`.
const POOL_FROM: f64 = 0.3;

/// The rest of the sun above [`POOL_FROM`], which the patch's strength is a share of.
/// Same value as the `0.7` in `sunPool`.
const POOL_SPAN: f64 = 0.7;

/// The smallest tongue of fire, the power of light that makes a full-sized one, and the
/// share of its size a tongue keeps over a banked fire, with the rest it gains as the
/// fire is fed. Same values as in `tongueSize` and `tongueShape`.
const TONGUE_LEAST: f64 = 0.18;
/// See [`TONGUE_LEAST`].
const TONGUE_FULL_POWER: f64 = 9.0;
/// See [`TONGUE_LEAST`].
const TONGUE_BANKED: f64 = 0.35;
/// See [`TONGUE_LEAST`].
const TONGUE_FED: f64 = 0.65;

/// How fast a tongue's two licks and its lean run, in radians a second; how far each
/// flame's first lick is out of step with the next, in radians; how much a lick widens
/// and lengthens the tongue; and how far it leans, in radians. Same values as in
/// `tongueShape`.
const LICK_QUICK: f64 = 17.0;
/// See [`LICK_QUICK`].
const LICK_QUICK_STEP: f64 = 3.0;
/// See [`LICK_QUICK`].
const LICK_SLOW: f64 = 9.1;
/// See [`LICK_QUICK`].
const LICK_WIDENS: f64 = 0.2;
/// See [`LICK_QUICK`].
const LICK_LENGTHENS: f64 = 0.45;
/// See [`LICK_QUICK`].
const LEAN_RATE: f64 = 6.0;
/// See [`LICK_QUICK`].
const LEAN: f64 = 0.15;

/// How a tongue of fire is stretched and leaned at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TongueShape {
  /// Its scale across.
  pub wide: f64,
  /// Its scale up.
  pub tall: f64,
  /// How far it leans, in radians.
  pub lean: f64,
}

/// How much of the fires' light is left at an hour of the day, 0–1: where people sleep
/// (`sleepers`), the fire is banked for the night and the room goes dim.
pub fn fires_fed(sleepers: bool, hour: f64) -> f64 {
  if sleepers {
    1.0 - FIRE_BANKED * abed(hour)
  } else {
    1.0
  }
}

/// The daylight the townsfolk go by, from the daylight there is and how hard it is
/// falling, both 0–1: rain empties the streets as surely as nightfall does. In a `cold`
/// place it falls as snow, which keeps nobody in.
pub fn folk_daylight(day: f64, fall: f64, cold: bool) -> f64 {
  day * (1.0 - RAIN_EMPTIES * if cold { 0.0 } else { fall })
}

/// How well the fires under the chimneys are burning at an hour of the day, 0–1.
pub fn smoke_fires(hour: f64) -> f64 {
  SMOKE_BANKED + SMOKE_MADE_UP * (1.0 - abed(hour))
}

/// Whether a light of this colour, `#rrggbb`, is a flame, which is drawn with a tongue
/// of fire: one whose colour is at full red.
pub fn is_flame(color: &str) -> bool {
  color.starts_with("#ff")
}

/// How big the tongue of fire of a flame of this brightness is drawn, 0–1.
pub fn tongue_size(power: f64) -> f64 {
  min(1.0, TONGUE_LEAST + power / TONGUE_FULL_POWER)
}

/// Says how the tongue of the place's flame `index`, from 0, is stretched and leaned at
/// `seconds`. `size` is from [`tongue_size`] and `fed` from [`fires_fed`].
pub fn tongue_shape(seconds: f64, index: f64, size: f64, fed: f64) -> TongueShape {
  let lick = sin(seconds * LICK_QUICK + index * LICK_QUICK_STEP) * sin(seconds * LICK_SLOW + index);
  let scale = size * (TONGUE_BANKED + TONGUE_FED * fed);

  TongueShape {
    wide: (1.0 + lick * LICK_WIDENS) * scale,
    tall: (1.0 + lick * LICK_LENGTHENS) * scale,
    lean: sin(seconds * LEAN_RATE + index) * LEAN,
  }
}

/// How strongly lit windows glow, from how dark it is, 0–1, and the hour. Only the
/// windows of an `outdoor` place, seen from the street, glow. Most households are abed
/// by one in the morning: the windows dim then, and brighten again before dawn.
pub fn window_glow(outdoor: bool, night: f64, hour: f64) -> f64 {
  if outdoor {
    night * WINDOW_GLOW * (1.0 - WINDOWS_DIMMED_ABED * abed(hour))
  } else {
    0.0
  }
}

/// How brightly the place's street lamp `index`, from 0, burns at `seconds`, from how
/// dark it is, 0–1. Each burns oil and wavers a little, out of step with the next.
pub fn street_lamp(seconds: f64, index: f64, night: f64) -> f64 {
  LAMP_POWER
    * night
    * (1.0
      + LAMP_WAVER
        * sin(seconds * LAMP_QUICK + index * LAMP_QUICK_STEP)
        * sin(seconds * LAMP_SLOW + index))
}

/// How bright the daylight that comes in at a room's door is, from the daylight there
/// is and how much of the sun the sky lets through, both 0–1.
pub fn door_daylight(day: f64, sun: f64) -> f64 {
  DOOR_DAYLIGHT * day * sun
}

/// How strong the patches of sun under one wall's windows are, 0–1. `side` is -1 for
/// the wall at negative x and 1 for the other, `sun_x` the x of the direction toward the
/// sun, `day` the daylight and `sun` how much of the sun the sky lets through, both 0–1.
pub fn sun_pool(side: f64, sun_x: f64, day: f64, sun: f64) -> f64 {
  let facing = max(0.0, sun_x * side);

  POOL_GLOW * facing * day * max(0.0, sun - POOL_FROM) / POOL_SPAN
}
