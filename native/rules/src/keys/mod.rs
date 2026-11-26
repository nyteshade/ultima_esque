//! What each key does, and what the use key and the take-off key decide. Mirrors
//! `renderer/key-bindings.js`.

mod double_tap;
mod key_action;
mod speech;
mod spoken_to;

pub use double_tap::{DOUBLE_TAP_MS, DoubleTap};
pub use key_action::{KeyAction, action_for};
pub use speech::{SPEECH_SECONDS, Speech};
pub use spoken_to::{Hailed, Met, SKIP_HOURS, hail_number, spoken_to, working_daylight};
