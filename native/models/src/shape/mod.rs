//! The bare shapes models are put together from, one per file: boxes, things turned on a
//! lathe, things swept along a path, lumps, sheets and the lattice walls are cut from.
//! Each returns a [`Shape`] standing on y = 0 unless it says otherwise.

mod ball;
mod bevel_block;
mod block;
mod lathe;
mod lattice;
mod lattice_skin;
mod outline;
mod shape;
mod sheet;
mod sweep;

pub use ball::{ball, lump};
pub use bevel_block::bevel_block;
pub use block::{block, cuboid};
pub use lathe::{capsule, cone, cylinder, frustum, lathe};
pub use lattice::Lattice;
pub use lattice_skin::{LatticeFace, LatticeSide, LatticeSkin};
pub use outline::{circle_outline, triangulate};
pub use shape::Shape;
pub(crate) use shape::scatter;
pub use sheet::{quad_sheet, ribbon};
pub use sweep::{Station, prism, sweep, torus, tube};
