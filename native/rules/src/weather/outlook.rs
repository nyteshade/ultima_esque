//! Whether the weather has driven people indoors. Mirrors `renderer/weather/outlook.js`.
//!
//! The JavaScript keeps how hard it is falling in a shared object the atmosphere sets each
//! frame; here it is an argument, so the rule has no state to forget to set.

/// How hard rain or snow must be coming down, 0–1, before people working outdoors go in.
/// Same value as `DRIVEN_IN` in outlook.js.
pub const DRIVEN_IN: f64 = 0.5;

/// Says whether people who work out of doors are still out in it: farmhands, anglers,
/// millers, lighthouse keepers and the gulls on the pier. True while rain or snow falls
/// less hard than [`DRIVEN_IN`]; `fall` is how hard it is falling, 0–1. A fall that is
/// not a number keeps everyone in, as `outlook.fall < DRIVEN_IN` does.
pub fn fair_enough_to_be_out(fall: f64) -> bool {
  fall < DRIVEN_IN
}
