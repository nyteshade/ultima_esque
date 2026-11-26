//! Getting a drawn picture off the GPU and onto disk.

mod read_rgba8;
mod write_rgba8_png;

pub(crate) use read_rgba8::read_rgba8;
pub(crate) use write_rgba8_png::write_rgba8_png;
