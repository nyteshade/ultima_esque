//! Which way a thing faces that is going somewhere. One rule for everything that
//! turns to face the way it moves: bats, birds, fish, herds, rabbits, travellers and their
//! mules. Mirrors `renderer/facing.js`.

use world::js_number::atan2;
use world::wrap::nearest_copy;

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

/// Says how far something went along one axis since it was last placed, in meters, on a
/// map that repeats every `period` meters along that axis: `now - before` exactly, unless
/// that is more than half the map. What follows a viewer is placed afresh each frame, and
/// the viewer may be handed over a whole map from where it last was: the same place. The
/// step is then measured from the copy of the last place nearest the new one, not across
/// the map. Mirrors `stepAcross`.
///
/// ```
/// use rules::facing::step_across;
///
/// // A bird a meter east of the seam of a map 5120 m across, last seen a meter west of it.
/// assert_eq!(step_across(1.0, 5119.0, 5120.0), 2.0);
/// assert_eq!(step_across(7.5, 7.0, 5120.0), 0.5);
/// ```
#[must_use]
pub fn step_across(now: f64, before: f64, period: f64) -> f64 {
  now - nearest_copy(before, now, period)
}
