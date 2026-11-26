//! Figures drawn over the picture, such as the frame time.
//!
//! - `digit_font.rs`: [`glyph_bits`], the built-in font of digits.
//! - `glyph_instance.rs`: [`GlyphInstance`], one character on screen.
//! - `layout_text.rs`: [`layout_text`], where each character of some lines of text goes.
//! - `overlay_renderer.rs` and `overlay.wgsl`: `OverlayRenderer`, the characters on the GPU.

mod digit_font;
mod glyph_instance;
mod layout_text;
mod overlay_renderer;

pub use digit_font::glyph_bits;
pub use glyph_instance::GlyphInstance;
pub use layout_text::layout_text;
pub(crate) use overlay_renderer::OverlayRenderer;
