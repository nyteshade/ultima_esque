//! The herds that graze the open country: which squares of the map have a herd, of what
//! animal and how many, and how each animal wanders, grazes, bolts and beds down. Mirrors
//! `renderer/wildlife/herd-range.js`, which `herds.js` draws.
//!
//! - `animal.rs`: [`Animal`], one grazing animal and the frame it lives through.
//! - `grazer_kind.rs`: [`GrazerKind`], what grazes on each kind of ground.
//! - `herd.rs`: [`Herd`] and [`settle_herd`], the herd of one square as it first stands.
//! - `herd_squares.rs`: [`HerdSquares`], how the map is divided into squares for herds.
//! - `herd_range.rs`: [`HerdRange`], the herds in the squares round the avatar.

mod animal;
mod grazer_kind;
mod herd;
mod herd_range;
mod herd_squares;

pub use animal::Animal;
pub use grazer_kind::{GRAZERS, GrazerKind, grazer_kind};
pub use herd::{Herd, settle_herd};
pub use herd_range::HerdRange;
pub use herd_squares::{HERD_RANGE, HerdSquares, herd_squares};
