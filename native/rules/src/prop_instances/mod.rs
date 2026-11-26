//! How one prop of the world file stands in its chunk: where, turned how far, how large
//! and what colour, and which cast of leaf a tree's crown takes. Mirrors
//! `renderer/prop-instances.js`.

mod leaf_tint;
mod prop_instance;

pub use leaf_tint::{LEAF_CASTS, NEEDLE_CASTS, is_evergreen, leaf_tint};
pub use prop_instance::{
  FROSTED, FULLY_SUNK, LEAF_SHADOW_FROM, PROP_SINK, PropInstance, SOLID_SHADOW_FROM, prop_instance,
  snow_terrain,
};
