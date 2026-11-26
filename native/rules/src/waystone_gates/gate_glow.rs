//! What colour a gate's light is. Mirrors `gateGlow` in `renderer/waystone-gates.js`.

use std::f64::consts::PI;

use world::js_number::cos;

use crate::color::Rgb;

/// The light of a gate under a new moon, as linear red, green and blue: a deep violet.
/// Same values as `GLOW_NEW_MOON` in waystone-gates.js.
pub const GLOW_NEW_MOON: Rgb = [0.22, 0.12, 0.62];

/// The light of a gate under a full moon: silver. Same values as `GLOW_FULL_MOON` in
/// waystone-gates.js.
pub const GLOW_FULL_MOON: Rgb = [0.78, 0.86, 1.0];

/// Half: the moon's lit share swings a half either side of a half. Same value as the
/// `0.5`s in `gateGlow`.
const HALF: f64 = 0.5;

/// Halves of a turn in a whole one. Same value as the `* 2` in `gateGlow`.
const HALF_TURNS: f64 = 2.0;

/// Says what colour a gate's light is, as linear red, green and blue: it follows the
/// moon, deep violet when the moon is new and silver when it is full. `moon_phase` is 0
/// new, 0.5 full, back to new at 1.
pub fn gate_glow(moon_phase: f64) -> Rgb {
  let lit = HALF - HALF * cos(moon_phase * PI * HALF_TURNS);
  let [new_red, new_green, new_blue] = GLOW_NEW_MOON;
  let [full_red, full_green, full_blue] = GLOW_FULL_MOON;

  [
    new_red + (full_red - new_red) * lit,
    new_green + (full_green - new_green) * lit,
    new_blue + (full_blue - new_blue) * lit,
  ]
}
