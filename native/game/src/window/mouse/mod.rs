//! Who has the mouse, the game or the desktop, decided with no window in it.
//!
//! - `mouse_hold.rs`: [`MouseHold`], the rule: what to do on each cue, and who has the mouse.
//! - `mouse_cue.rs`: [`MouseCue`], what can happen: focus gained or lost, a click, Escape.
//! - `mouse_action.rs`: [`MouseAction`], what the window is then to do.

mod mouse_action;
mod mouse_cue;
mod mouse_hold;

pub use mouse_action::MouseAction;
pub use mouse_cue::MouseCue;
pub use mouse_hold::MouseHold;
