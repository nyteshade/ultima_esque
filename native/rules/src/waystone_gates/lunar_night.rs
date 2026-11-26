//! Which night of the moon's month it is. Mirrors `lunarNight` in
//! `renderer/waystone-gates.js`.

use world::js_number::to_uint32;

/// The night of the month turns over at midday, half a day after the moon's own day
/// does, so that one night, from dusk through midnight to dawn, is all one night of the
/// month. Same value as `NIGHT_TURNS_AT` in waystone-gates.js.
const NIGHT_TURNS_AT: f64 = 0.5;

/// Says which night of the moon's month it is: a whole number from 0 up to `month`, the
/// days in the month. `moon_phase` is the phase as the sky draws it: 0 new, 0.5 full,
/// back to new at 1. `None` for a phase or a month that names no night: less than none,
/// or not a number (-1 in the JavaScript).
pub fn lunar_night(moon_phase: f64, month: u32) -> Option<u32> {
  let days = f64::from(month);
  let night = (moon_phase * days + NIGHT_TURNS_AT).floor() % days;

  (night >= 0.0).then(|| to_uint32(night))
}
