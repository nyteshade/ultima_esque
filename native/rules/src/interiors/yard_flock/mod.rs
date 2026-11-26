//! The hens and sheep of a village. Mirrors `renderer/interiors/yard-flock.js`.

mod yard_animal;
mod yard_flock;

pub use yard_animal::YardAnimal;
pub use yard_flock::{ANIMALS, FEATHERS, HENS, YardFlock};
