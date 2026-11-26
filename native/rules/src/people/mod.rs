//! The people met on the road and at sea: travellers, their camps and the ships. Mirrors the
//! rules in `renderer/people/`, one rule to a file.
//!
//! - `campfire.rs`: how a camper's fire flares, burns down and is heard
//!   (`campfire-burn.js`).
//! - `ships/`: [`ShipCourses`], the ships at sea near the avatar (`ship-courses.js`).
//! - `travellers/`: [`RoadWalkers`], the travellers on the roads, their mules and their
//!   camps (`road-walkers.js`).

mod campfire;
mod ships;
mod travellers;

pub use campfire::{
  EARSHOT, FIRE_AHEAD, FIRE_LIGHT, FIRE_LIGHT_COLOR, FIRE_LIGHT_DECAY, FIRE_LIGHT_REACH,
  FLAME_COLOR, fire_fed, fire_flare, fire_heard, fire_light, fire_place, flame_size,
};
pub use ships::{FLEET, STERN_LANTERN, Ship, ShipCourses};
pub use travellers::{
  ASLEEP_LEAN, ASLEEP_LIFT, CAMPERS, CLOAKS, COMPANY, Fire, HAIR, HOSE, Mule, RoadWalkers, Walker,
};
