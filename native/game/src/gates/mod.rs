//! The gates at the waystones as the game has them: the avatar carried through one, the
//! picture faded across, and the ovals of light a frame draws. The rules are
//! `rules::waystone_gates` and `rules::gate_crossing`; this joins them to the avatar, the
//! land and the frame, as `renderer/waystone-travel.js` does in the browser.
//!
//! - `gate_frame.rs`: [`GateFrame`], what a frame shows of a crossing: the fade and the
//!   HUD's line.
//! - `gate_walk.rs`: [`GateWalk`], one avatar among the gates, a frame at a time.
//! - `gate_sight.rs`: [`GateSight`], the gates a frame draws, which the window, a
//!   screenshot and a bench all ask.

mod gate_frame;
mod gate_sight;
mod gate_walk;

pub use gate_frame::GateFrame;
pub use gate_sight::GateSight;
pub use gate_walk::GateWalk;
