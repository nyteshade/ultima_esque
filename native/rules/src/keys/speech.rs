//! What was last said to the avatar.

use crate::frame_step::frame_length;

/// How long something said stays on screen, in seconds. Same value as `SPEECH_SECONDS`
/// in key-bindings.js.
pub const SPEECH_SECONDS: f64 = 5.0;

/// Holds what was last said to the avatar, for as long as it stays on screen. Mirrors
/// `createSpeech`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Speech {
  /// What was said.
  said: String,
  /// How long it still stays on screen, in seconds.
  left: f64,
}

impl Speech {
  /// Nothing said yet.
  pub fn new() -> Self {
    Self::default()
  }

  /// Takes what someone said. An empty reply changes nothing.
  pub fn say(&mut self, reply: &str) {
    if !reply.is_empty() {
      reply.clone_into(&mut self.said);
      self.left = SPEECH_SECONDS;
    }
  }

  /// Lets a frame of `dt` seconds pass, as [`frame_length`] takes it.
  pub fn tick(&mut self, dt: f64) {
    self.left -= frame_length(dt);
  }

  /// What was just said, in quotation marks, or an empty string once it has been on
  /// screen long enough.
  pub fn speech(&self) -> String {
    if self.left > 0.0 {
      format!("“{}”", self.said)
    } else {
      String::new()
    }
  }
}
