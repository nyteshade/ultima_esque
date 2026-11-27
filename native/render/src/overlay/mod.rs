//! Panels of text drawn over the picture: the readout, the help line and what the window
//! measures, in a font built into the program.
//!
//! - `glyph_art.rs`: the drawing of every character the font has.
//! - `glyph_font.rs`: [`glyph_bits`], [`missing_glyph_bits`] and [`font_characters`], the
//!   built-in 5 by 9 font made from those drawings.
//! - `overlay_quad.rs`: [`OverlayQuad`], one plate or one character on screen.
//! - `panel_corner.rs`: [`PanelCorner`], which corner a panel stands in.
//! - `panel_style.rs`: [`PanelStyle`], how a panel looks: the browser version's two.
//! - `text_panel.rs`: [`TextPanel`], some lines of text in one corner.
//! - `text_metrics.rs`: `TextMetrics`, how large text is drawn on a display of a scale.
//! - `layout_panels.rs`: [`layout_panels`], where each panel and character goes.
//! - `overlay_renderer.rs` and `overlay.wgsl`: `OverlayRenderer`, the panels on the GPU.

mod glyph_art;
mod glyph_font;
mod layout_panels;
mod overlay_quad;
mod overlay_renderer;
mod panel_corner;
mod panel_style;
mod text_metrics;
mod text_panel;

pub use glyph_font::{font_characters, glyph_bits, missing_glyph_bits};
pub use layout_panels::layout_panels;
pub use overlay_quad::OverlayQuad;
pub(crate) use overlay_renderer::OverlayRenderer;
pub use panel_corner::PanelCorner;
pub use panel_style::PanelStyle;
pub use text_panel::TextPanel;
