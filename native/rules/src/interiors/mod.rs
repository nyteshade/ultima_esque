//! Rules about the people and the places inside settlements. Mirrors the plain rule
//! modules in `renderer/interiors/`.

mod air;
pub mod climate;
pub mod dungeon;
pub mod flicker;
pub mod furnishing;
pub mod hours;
mod indoor_step;
mod pick;
mod place_key;
pub mod place_light;
pub mod place_side;
mod plan_layout;
mod regional_style;
mod resident_days;
pub mod room_light;
mod room_plan;
pub mod room_sizes;
pub mod rooms;
pub mod small_talk;
pub mod smoke_puffs;
mod standing_room;
pub mod tap_room;
mod townsfolk_walks;
pub mod wall_spot;
mod yard_flock;
pub mod yard_sizes;

pub use air::Air;
pub use indoor_step::{IndoorStep, RUN_SPEED, WALK_SPEED};
pub use place_key::{DungeonStyle, PlaceKey, PlaceKind, entry_for};
pub use plan_layout::{GROUND_PER_PERSON, PlanLayout};
pub use regional_style::{RegionalStyle, regional_style};
pub use resident_days::{BED_TOP, ResidentDay, ResidentDays};
pub use room_plan::RoomPlan;
pub use standing_room::{AVATAR_RADIUS, StandingRoom};
pub use townsfolk_walks::{HAIR, SKIN, TUNICS, TownsfolkWalks, Townsperson};
pub use yard_flock::{ANIMALS, FEATHERS, HENS, YardAnimal, YardFlock};
