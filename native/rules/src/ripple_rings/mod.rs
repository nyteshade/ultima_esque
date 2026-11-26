//! The rings that spread over the water from anything moving in its surface. Mirrors
//! `renderer/ripple-rings.js`.
//!
//! - `ripple_rings.rs`: [`RippleRings`], which rings are alive and how far each has
//!   spread.
//! - `shown_ring.rs`: [`ShownRing`], one ring as it shows now, with [`ring_radius`] and
//!   [`ring_glow`].

mod ripple_rings;
mod shown_ring;

pub use ripple_rings::{RING_BAND, RING_COUNT, RING_LIFE, RING_LIFT, RING_SIDES, RippleRings};
pub use shown_ring::{ShownRing, ring_glow, ring_radius};
