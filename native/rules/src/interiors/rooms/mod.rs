//! The plans of the places that aren't generated, one to a file. Mirrors
//! `renderer/interiors/rooms/` and `renderer/interiors/plans.js`.

mod barracks;
mod citadel_yard;
mod cottage;
mod great_hall;
mod hall;
mod inn;
mod keep_yard;
mod plan_for;
mod sanctum;
mod throne_hall;
mod town;
mod village_green;

pub use barracks::barracks;
pub use citadel_yard::citadel_yard;
pub use cottage::cottage;
pub use great_hall::great_hall;
pub use hall::hall;
pub use inn::inn;
pub use keep_yard::keep_yard;
pub use plan_for::plan_for;
pub use sanctum::sanctum;
pub use throne_hall::throne_hall;
pub use town::town;
pub use village_green::village_green;
