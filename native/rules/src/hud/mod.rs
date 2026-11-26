//! What the on-screen readout says, where and when. Mirrors `renderer/hud-text.js`.

mod hud_text;

pub use hud_text::{
  HudAvatar, HudLandmark, HudScene, HudText, WRITE_EVERY_MS, clock_text, mode_text,
};
