//! The sky: the dome by day and by night, the stars, the haze at the horizon, the sun with
//! its glow and the moon at its phase. What each shows and when is answered by
//! `rules::sky`; this only draws it.
//!
//! - `sky_renderer.rs`: `SkyRenderer`, the three things drawn and the pass that draws them.
//! - `sky_values.rs`: `SkyValues`, what the sky's shaders are told each frame.
//! - `sky_constants.rs`: `sky_constants`, the fixed figures of `rules::sky` and
//!   `rules::moon` as the shaders read them.
//! - `star_instance.rs`: `StarInstance`, one star as its vertex buffer stores it.
//! - `sky.wgsl`: what all three shaders share. `sky_back.wgsl`: the dome. `sky_stars.wgsl`:
//!   the stars. `sky_front.wgsl`: haze, glow, sun, moon and overcast.

mod sky_constants;
mod sky_renderer;
mod sky_values;
mod star_instance;

pub(crate) use sky_renderer::SkyRenderer;
