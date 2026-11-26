//! The ships at sea: where one appears, how it sails and steers clear of shoals and ice,
//! when it is left behind, and where its wake spreads. Mirrors
//! `renderer/people/ship-courses.js`, which `ships.js` draws.
//!
//! - `ship.rs`: [`Ship`], one ship as it sails and shows.
//! - `ship_courses.rs`: [`ShipCourses`], the ships near the avatar.

mod ship;
mod ship_courses;

pub use ship::Ship;
pub use ship_courses::{FLEET, STERN_LANTERN, ShipCourses};
