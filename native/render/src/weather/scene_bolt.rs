//! What a frame shows of a bolt of lightning.

use rules::weather::Bolt;

/// The bolt of the last strike, while its flash lasts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneBolt<'frame> {
  /// The bolt's path (`rules::weather::Bolt::lay`).
  pub bolt: &'frame Bolt,
  /// Where it stands, in meters east, up and south: its foot (`Bolt::foot`) for the eye it
  /// was struck round. Need not be wrapped onto the map.
  pub foot: [f64; 3],
  /// How much of its light it adds to the picture, 0–1 (`rules::weather::bolt_glow`).
  pub opacity: f64,
}
