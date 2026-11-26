//! Seeded randomness: the integer hash and the generator. Mirrors `shared/rng.mjs`.

mod hash_ints;
mod mulberry32;

pub use hash_ints::hash_ints;
pub use mulberry32::Mulberry32;
