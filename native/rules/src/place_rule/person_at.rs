//! Who the avatar stands close enough to speak to. Mirrors `personAt` and `talkKey` in
//! `renderer/place-rule.js`.

use world::js_number::hypot;

use super::door_at::{DoorReach, door_at};

/// How near someone must be to be spoken to, in meters. Same value as `SPEAKING_REACH`
/// in place-rule.js.
pub const SPEAKING_REACH: f64 = 2.1;

/// What a person's place along x counts for in the number their words are picked by.
/// Same value as the `13` in `talkKey`.
const KEY_FROM_X: f64 = 13.0;

/// What their place along z counts for. Same value as the `7` in `talkKey`.
const KEY_FROM_Z: f64 = 7.0;

/// Finds the person the avatar is standing close enough to speak to, inside a place: the
/// place in `people` of the first within reach, unless a door is at hand and no farther
/// off than they are. `people` is where each person is now, as `(x, z)` in meters, and
/// `x` and `z` where the avatar is. A guard standing by a gate can still be spoken to:
/// whichever of the person and the door is nearer is the one E acts on.
pub fn person_at(people: &[(f64, f64)], doors: &[DoorReach], x: f64, z: f64) -> Option<usize> {
  let away = |spot_x: f64, spot_z: f64| hypot(spot_x - x, spot_z - z);
  let found = people
    .iter()
    .position(|&(person_x, person_z)| away(person_x, person_z) < SPEAKING_REACH)?;
  let &(person_x, person_z) = people.get(found)?;
  let nearer_than_the_door = door_at(doors, x, z)
    .and_then(|at| doors.get(at))
    .is_none_or(|door| away(person_x, person_z) < away(door.x, door.z));

  nearer_than_the_door.then_some(found)
}

/// The number `interiors::small_talk` picks a person's words by, from where they are, in
/// meters.
pub fn talk_key(person_x: f64, person_z: f64) -> f64 {
  person_x * KEY_FROM_X + person_z * KEY_FROM_Z
}
