//! The rabbits in the grass round the avatar: where one is found, when it is out, how it
//! nibbles, shuffles and bolts. Mirrors `renderer/wildlife/rabbit-warren.js`, which
//! `rabbits.js` draws.
//!
//! - `rabbit.rs`: [`Rabbit`], one rabbit and the frame it lives through.
//! - `rabbit_land.rs`: [`RabbitLand`], the ground as rabbits know it.
//! - `rabbit_warren.rs`: [`RabbitWarren`], the few rabbits kept near the avatar.

mod rabbit;
mod rabbit_land;
mod rabbit_warren;

pub use rabbit::Rabbit;
pub use rabbit_land::{RABBIT_HOME, RabbitLand, WHITE_COUNTRY};
pub use rabbit_warren::{RABBIT_COATS, RabbitWarren, WARREN, WINTER_COAT};
