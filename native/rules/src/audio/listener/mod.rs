//! What there is to hear by where the listener stands. Mirrors
//! `renderer/audio/listener.js`.
//!
//! - `outdoor_listener.rs`: [`OutdoorListener`], out in the world, with
//!   [`listen_outdoors`].
//! - `indoor_listener.rs`: [`IndoorListener`], inside a place, with [`listen_indoors`].
//! - `cold.rs`: what the cold silences for both.

mod cold;
mod indoor_listener;
mod outdoor_listener;

pub use indoor_listener::{IndoorListener, listen_indoors};
pub use outdoor_listener::{OutdoorListener, listen_outdoors};
