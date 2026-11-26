//! What the cold silences, out in the world and in a yard alike. Mirrors `lifeInTheCold`
//! and `rainHeard` in `renderer/audio/listener.js`.

/// Where it freezes, nothing sings with less daylight than this, 0–1. Same value as
/// `COLD_SILENT_BELOW_DAY` in listener.js.
const COLD_SILENT_BELOW_DAY: f64 = 0.5;

/// How much birdsong and insect noise a place has once the cold is counted, 0–1: no
/// crickets sing where it freezes, so the cold country, and a yard in it, is silent after
/// dark. `life` is how much the place has in mild weather, 0–1, `freezing` is true where
/// rain falls as snow, and `day` is how much daylight there is, 0–1.
pub(super) fn life_in_the_cold(life: f64, freezing: bool, day: f64) -> f64 {
  if freezing && day < COLD_SILENT_BELOW_DAY {
    0.0
  } else {
    life
  }
}

/// How hard rain is heard falling, 0–1: snow is silent, on the ground and on a roof
/// alike. `fall` is how hard rain or snow is coming down, 0–1, and `freezing` is true
/// where it falls as snow.
pub(super) fn rain_heard(fall: f64, freezing: bool) -> f64 {
  if freezing { 0.0 } else { fall }
}
