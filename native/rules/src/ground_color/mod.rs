//! The colour of the ground and what it is made of. Mirrors
//! `renderer/terrain/ground-color.js`.
//!
//! - `ground_palette.rs`: [`GroundPalette`], the colours and kinds of ground of one world.
//! - `ground_made.rs`: [`GroundMade`], what a terrain's ground is made of.
//! - `ground_cover.rs`: [`GroundCover`], the answer at one vertex.
//! - `ground_color.rs`: [`ground_color`], the rule.
//! - `blend.rs`: `blend`, the four terrains stored at a vertex added up.

mod blend;
mod ground_color;
mod ground_cover;
mod ground_made;
mod ground_palette;

pub use ground_color::ground_color;
pub use ground_cover::GroundCover;
pub use ground_made::GroundMade;
pub use ground_palette::GroundPalette;
