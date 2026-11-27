//! The townsfolk who stroll about an open-air place. Mirrors
//! `renderer/interiors/townsfolk-walks.js`.

mod townsfolk_walks;
mod townsperson;

pub use townsfolk_walks::{HAIR, SKIN, TUNICS, TownsfolkWalks};
pub use townsperson::Townsperson;
