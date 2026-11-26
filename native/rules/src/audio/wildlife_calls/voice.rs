//! How every tone of one animal's call rises and dies away.

use super::wave::Wave;

/// The envelope and wave shared by every tone of one animal. `Voice` in
/// wildlife-calls.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voice {
  /// The wave each tone is.
  pub wave: Wave,
  /// How long a tone takes to rise, in a straight line, from silence to the call's
  /// loudness, in seconds.
  pub attack: f64,
  /// How long after its start a tone has died away to [`Voice::fade_to`], in seconds.
  pub fade: f64,
  /// The loudness a tone dies away to. Above 0 the fall is exponential; to 0 it is a
  /// straight line.
  pub fade_to: f64,
  /// How long after its start a tone is cut off, in seconds.
  pub stop: f64,
}
