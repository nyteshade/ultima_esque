//! Choosing how much detail a thing is drawn with from how large it is on screen. No GPU.
//!
//! - `view_scale.rs`: [`ViewScale`], how many pixels a length covers at a distance.
//! - `detail_chooser.rs`: [`DetailChooser`], the level of detail to draw with, held steady
//!   against flicker. The ground and the things on it use it.
//! - `haze_clarity.rs`: [`HazeClarity`], how much of a thing's detail the haze leaves.

mod detail_chooser;
mod haze_clarity;
mod view_scale;

pub use detail_chooser::DetailChooser;
pub use haze_clarity::HazeClarity;
pub use view_scale::ViewScale;
