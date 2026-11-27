//! The air at one moment: how the time of day and the weather light the world and colour
//! its haze. Mirrors `advance` in `renderer/atmosphere.js`.
//!
//! - `air.rs`: [`Air`], the answer.
//! - `flash_lift.rs`: [`flash_sky`] and [`FLASH_LIFT`], how much a flash of lightning lights
//!   the world. Mirrors `renderer/weather/flash-light.js`.
//! - `conditions.rs`: [`Conditions`], the weather it is worked out under. Mirrors the
//!   `Conditions` of `renderer/weather/weather.js`.

mod air;
mod conditions;
mod flash_lift;

pub use air::Air;
pub use conditions::Conditions;
pub use flash_lift::{CLEAR_NOON_LIGHT, FLASH_LIFT, flash_sky};
