//! How the beams of a lighthouse show. Mirrors `beamSweep` in
//! `renderer/harbour-fittings.js`.

use world::js_number::min;

/// How strong a lighthouse beam is with the lamps fully lit, as opacity added to the
/// picture. Same value as `BEAM_FULL` in harbour-fittings.js.
const BEAM_FULL: f64 = 0.11;

/// A beam fainter than this is not drawn. Same value as `BEAM_SEEN_FROM`.
const BEAM_SEEN_FROM: f64 = 0.005;

/// How fast the beams sweep round, in radians a second. Same value as `BEAM_SWEEP`.
const BEAM_SWEEP: f64 = 0.5;

/// The beams of a lighthouse for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeamSweep {
  /// How much the beams add to the picture.
  pub opacity: f64,
  /// Whether they are drawn at all.
  pub shown: bool,
  /// How far round they have swept, in radians.
  pub turn: f64,
}

/// Says how the beams of a lighthouse show. `lamp` is how brightly the lamps glow, 0 by
/// day to 1.6 at night, and `seconds` the frame's time. The beams show only after dark,
/// when the lamp glass is lit.
pub fn beam_sweep(lamp: f64, seconds: f64) -> BeamSweep {
  let opacity = min(1.0, lamp) * BEAM_FULL;

  BeamSweep {
    opacity,
    shown: opacity > BEAM_SEEN_FROM,
    turn: seconds * BEAM_SWEEP,
  }
}
