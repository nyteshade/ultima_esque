//! The sky: what it shows at a moment, the colours of its dome, its stars, and the sizes
//! of everything in it. Mirrors `renderer/sky.js`.
//!
//! - `sky_look.rs`: [`SkyLook`], what `update` sets for a time of day and a weather.
//! - `dome.rs`: [`dome_color`], the day sky from horizon to zenith.
//! - `star.rs`: [`Star`], one star as it is painted, and where in the sky that puts it.
//! - `star_field.rs`: [`star_field`], every star, in the order they are painted.
//! - `sky_shape.rs`: the sizes, distances and fades of the sky's parts.

mod dome;
mod sky_look;
pub mod sky_shape;
mod star;
mod star_field;

pub use dome::{DOME_DEEPENING, HORIZON, ZENITH, dome_color};
pub use sky_look::{OVERCAST, SkyLook};
pub use star::Star;
pub use star_field::{STAR_COUNT, star_field};
