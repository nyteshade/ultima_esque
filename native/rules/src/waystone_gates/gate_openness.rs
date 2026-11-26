//! How far open the gates stand. Mirrors `gateOpenness` in
//! `renderer/waystone-gates.js`.

use world::noise::smoothstep;

/// How high the moon must stand for a gate to begin to open, as the height of the unit
/// vector toward it: on the horizon. Same value as `MOON_UP_FROM` in waystone-gates.js.
pub const MOON_UP_FROM: f64 = 0.0;

/// How high the moon must stand for a gate to stand fully open: a tenth, about six
/// degrees, which the moon climbs in under half an hour of the day. Same value as
/// `MOON_UP_FULL` in waystone-gates.js.
pub const MOON_UP_FULL: f64 = 0.1;

/// How low the sun must have sunk for a gate to begin to open, as the height of the unit
/// vector toward it: on the horizon. Same value as `SUN_DOWN_FROM` in waystone-gates.js.
pub const SUN_DOWN_FROM: f64 = 0.0;

/// How low the sun must have sunk for a gate to stand fully open: as far below the
/// horizon as the moon must be above. Same value as `SUN_DOWN_FULL` in waystone-gates.js.
pub const SUN_DOWN_FULL: f64 = -0.1;

/// Says how far open the gates stand: 0 shut, 1 fully open. `sun_height` and
/// `moon_height` are the heights of the unit vectors toward the sun and the moon, -1 to
/// 1, as `daylight` gives them. A gate is open only while the moon is above the horizon
/// and the sun below it, and opens and closes over a short while, never at once.
pub fn gate_openness(sun_height: f64, moon_height: f64) -> f64 {
  smoothstep(MOON_UP_FROM, MOON_UP_FULL, moon_height)
    * (1.0 - smoothstep(SUN_DOWN_FULL, SUN_DOWN_FROM, sun_height))
}
