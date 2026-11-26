//! One short sound of the soundscape.

use crate::audio::noise_plan::BurstPlan;
use crate::audio::wildlife_calls::WildlifeCall;

/// One short sound to play now: a burst of noise or an animal's call. `Sound` in
/// soundscape-events.js.
#[derive(Debug, Clone, PartialEq)]
pub enum Sound {
  /// A footstep.
  Step(BurstPlan),
  /// A crackle of the fire.
  Crackle(BurstPlan),
  /// A bird call, in the bird's voice.
  Bird(WildlifeCall),
  /// A cricket's chirp, in the cricket's voice.
  Cricket(WildlifeCall),
  /// A frog's croak, in the frog's voice.
  Frog(WildlifeCall),
}

impl Sound {
  /// The name the JavaScript knows the kind of sound by.
  #[must_use]
  pub fn kind(&self) -> &'static str {
    match self {
      Self::Step(_) => "step",
      Self::Crackle(_) => "crackle",
      Self::Bird(_) => "bird",
      Self::Cricket(_) => "cricket",
      Self::Frog(_) => "frog",
    }
  }
}
