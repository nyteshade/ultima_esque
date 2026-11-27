//! The flames of the frame's lamps: every hearth, candle, sconce and lantern shows a flame
//! where its light comes from.
//!
//! - `flame_renderer.rs`: `FlameRenderer`, which draws one flame for each lamp that has
//!   one, read from the frame's own list of lamps.
//! - `flame_constants.rs`: `FLAME_CLOCK_SECONDS` and the figures the flame shader is
//!   drawn with.
//! - `flame.wgsl`: the flame, worked out pixel by pixel.

mod flame_constants;
mod flame_renderer;

pub(crate) use flame_constants::FLAME_CLOCK_SECONDS;
pub(crate) use flame_renderer::FlameRenderer;
