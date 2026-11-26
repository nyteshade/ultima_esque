//! Moving between places: which landmark's entrance the avatar stands at, which door or
//! person inside a place it is near enough to use, what pressing E then does, and the way
//! back out that is remembered. Mirrors `renderer/place-rule.js`, one rule to a file.
//! Which place a landmark opens into is `interiors`' `entry_for`.

mod door_at;
mod doorway_of;
mod path_of;
mod person_at;
mod place_use;
mod trail;

pub use door_at::{DoorReach, door_at};
pub use doorway_of::{DOORWAY_REACH, doorway_of};
pub use path_of::{PATH_BETWEEN, path_of};
pub use person_at::{SPEAKING_REACH, person_at, talk_key};
pub use place_use::{DoorLeads, PlaceUse, place_use};
pub use trail::{BACK_FROM_DOOR, Trail, WayBack};
