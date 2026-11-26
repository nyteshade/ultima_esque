//! Keys turned into what the avatar and its camera do. Mirrors `renderer/input.js` and the
//! parts of `renderer/keys.js` that phase 2 has something for.
//!
//! - `key.rs`: [`Key`], the keys that mean something.
//! - `held_keys.rs`: [`HeldKeys`], which keys are down, as movement.
//! - `key_bindings.rs`: [`KeyBindings`] and [`Command`], what a key press does.

mod held_keys;
mod key;
mod key_bindings;

pub use held_keys::HeldKeys;
pub use key::Key;
pub use key_bindings::{Command, KeyBindings};
