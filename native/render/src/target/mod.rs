//! What a scene is drawn into.
//!
//! - `offscreen_target.rs`: [`OffscreenTarget`], a picture with no window, saved as a PNG.
//! - `window_surface.rs`: [`WindowSurface`], a window's surface.
//! - `window_frame.rs`: [`WindowFrame`], one frame of a window while it is being drawn.
//! - `submit_frame.rs`: `submit_frame`, the encoding and submitting both share.
//! - `warm_up.rs`: `warm_up`, the first view drawn until the GPU is up to speed.

mod offscreen_target;
mod submit_frame;
mod warm_up;
mod window_frame;
mod window_surface;

pub use offscreen_target::OffscreenTarget;
pub use window_frame::WindowFrame;
pub use window_surface::WindowSurface;
