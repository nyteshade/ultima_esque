//! The animals of the open world: herds, rabbits, birds, bats, insects and fish. Mirrors the
//! rules in `renderer/wildlife/`, one rule to a file.
//!
//! - `bats.rs`: [`BatColony`], the bats that hunt overhead at dusk (`bat-colony.js`).
//! - `birds.rs`: [`BirdFlock`], the flock that wheels in the sky (`bird-flock.js`).
//! - `fish.rs`: [`FishSchool`], the fish round a camera under the sea (`fish-school.js`).
//! - `grazer.rs`: how a grazing animal moves its legs and its neck (`grazer-gait.js`).
//! - `herds/`: [`HerdRange`], the herds that graze the open country (`herd-range.js`).
//! - `insects.rs`: [`InsectSwarm`], butterflies by day and fireflies by night
//!   (`insect-swarm.js`).
//! - `rabbits/`: [`RabbitWarren`], the rabbits in the grass round the avatar
//!   (`rabbit-warren.js`).

mod bats;
mod birds;
mod fish;
mod grazer;
mod herds;
mod insects;
mod rabbits;

pub use bats::{BAT_COLOR, BAT_COUNT, BatColony, ShownBat};
pub use birds::{BirdFlock, FLOCK, GULL_COLOR, INLAND_COLOR, ShownBird, ShownFlock};
pub use fish::{FISH_COLORS, FishSchool, SCHOOL, ShownFish, ShownSchool};
pub use grazer::{
  GRAZER_LEGS, LEG_BEATS, LYING_FOLD, MULE_NECK, WALK_SWING, grazer_leg, grazer_neck, leg_swing,
  mule_swing,
};
pub use herds::{
  Animal, GRAZERS, GrazerKind, HERD_RANGE, Herd, HerdRange, HerdSquares, grazer_kind, herd_squares,
  settle_herd,
};
pub use insects::{
  GLOW_COLOR, GROWTH, InsectSwarm, SWARM, SWARM_RANGE, ShownInsect, ShownSwarm, SwarmAir,
  WING_COLORS, insects_wanted,
};
pub use rabbits::{
  RABBIT_COATS, RABBIT_HOME, Rabbit, RabbitLand, RabbitWarren, WARREN, WHITE_COUNTRY, WINTER_COAT,
};
