//! Reference probe for wgpu 30 and winit 0.30, shared by the `offscreen` and `window` binaries.
//!
//! This file is the index: one line per file, each file holding the one thing it is named for.
//!
//! - `gpu.rs`: [`Gpu`], the adapter, device and queue.
//! - `uncaptured_errors.rs`: `UncapturedErrors`, which turns wgpu's validation panics into
//!   errors.
//! - `probe_error.rs`: [`ProbeError`], every way the probe can fail.
//! - `triangle.rs` and `triangle.wgsl`: [`Triangle`], one pipeline and vertex buffer to draw.
//! - `pass_timer.rs`: [`PassTimer`], the GPU time of one pass from timestamp queries.
//! - `read_buffer.rs`: `read_buffer`, copies a GPU buffer's contents to CPU memory.
//! - `wait_for_gpu.rs`: `wait_for_gpu`, blocks until submitted work has finished.
//! - `read_rgba8.rs`: [`read_rgba8`], copies a rendered texture to CPU memory.
//! - `write_rgba8_png.rs`: [`write_rgba8_png`], writes those pixels as a PNG file.
//! - `window_renderer.rs`: [`WindowRenderer`], a surface on a winit window.

mod gpu;
mod pass_timer;
mod probe_error;
mod read_buffer;
mod read_rgba8;
mod triangle;
mod uncaptured_errors;
mod wait_for_gpu;
mod window_renderer;
mod write_rgba8_png;

pub use gpu::Gpu;
pub use pass_timer::PassTimer;
pub use probe_error::ProbeError;
pub use read_rgba8::read_rgba8;
pub use triangle::Triangle;
pub use window_renderer::WindowRenderer;
pub use write_rgba8_png::write_rgba8_png;
