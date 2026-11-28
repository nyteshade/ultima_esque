//! Props: the trees, shrubs, rocks and small growth the world file scatters over the
//! land, each a model at true scale with natural variation from a seed.

mod ground;
mod prop;
mod prop_size;
mod species;
pub(crate) mod tree;

pub use prop::{PROP_VARIANTS, Prop};
pub use prop_size::PropSize;
pub use species::PropSpecies;
