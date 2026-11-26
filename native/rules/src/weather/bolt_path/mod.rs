//! A lightning bolt: how far off it falls, on which bearing, and the path it takes from
//! the cloud to the ground. Mirrors `renderer/weather/bolt-path.js`.
//!
//! - `ribbon.rs`: [`BoltPoint`], one point of a ribbon, and how a ribbon is laid.
//! - `bolt.rs`: [`Bolt`], the trunk and its fork, and where the bolt stands.
//! - `bolt_glow.rs`: [`BoltGlow`], how the bolt shows for a flash.

mod bolt;
mod bolt_glow;
mod ribbon;

pub use bolt::{BOLT_FAR, BOLT_FOOT_BELOW_EYE, BOLT_NEAR, BOLT_TOP, Bolt, FAR_THUNDER};
pub use bolt_glow::{BOLT_GAIN, BOLT_SHOWS_FROM, BoltGlow, bolt_glow};
pub use ribbon::{BOLT_POINTS, BoltPoint, KINKS};
