//! Choosing how much detail a thing is drawn with from how large it is on screen. No GPU.
//!
//! - `view_scale.rs`: [`ViewScale`], how many pixels a length covers at a distance.
//! - `detail_chooser.rs`: [`DetailChooser`], the level of detail to draw with, held steady
//!   against flicker. The ground uses it now; props and buildings will.

mod detail_chooser;
mod view_scale;

pub use detail_chooser::DetailChooser;
pub use view_scale::ViewScale;
