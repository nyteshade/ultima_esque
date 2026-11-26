//! The air at one moment: how the time of day and the weather light the world and colour
//! its haze. Mirrors `advance` in `renderer/atmosphere.js`.
//!
//! - `air.rs`: [`Air`], the answer.
//! - `conditions.rs`: [`Conditions`], the weather it is worked out under. Mirrors the
//!   `Conditions` of `renderer/weather/weather.js`.

mod air;
mod conditions;

pub use air::Air;
pub use conditions::Conditions;
