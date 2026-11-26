//! Which way a thing faces that is going somewhere. One rule for everything that
//! turns to face the way it moves: bats, birds, fish, herds, rabbits, travellers and their
//! mules. Mirrors `renderer/facing.js`.

use world::js_number::atan2;

/// Says which way something faces that is going `east` and `south` at once, in any one
/// unit: the heading in radians, 0 for south and a quarter turn for east, as a model that
/// faces +z is turned about the upright axis. 0 for one going nowhere.
///
/// A heading worked out from two places close together is only as good as the places: a
/// place a hair off turns the heading by far more than a hair. So the fixtures hold this
/// rule to the steps the JavaScript took, and each creature's place to its own.
#[must_use]
pub fn facing(east: f64, south: f64) -> f64 {
  atan2(east, south)
}
