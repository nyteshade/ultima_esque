//! One gate of light as a frame is told of it.

use rules::color::Rgb;

/// One open gate to draw: two upright ovals of light crossed at right angles, so the gate
/// is seen from every side, `rules::waystone_gates::GATE_WIDTH` wide and `GATE_HEIGHT`
/// tall. Mirrors what `createGateLights` in `renderer/waystone-gate-lights.js` sets of each
/// gate, with the way the stone's ring is turned beside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateOval {
  /// Where the middle of the gate stands, in meters east of the map's west edge, above
  /// mean sea level and south of the map's north edge. It need not be wrapped onto the
  /// map: the copy nearest the camera is drawn.
  pub position: [f64; 3],
  /// How the stone's ring is turned about the vertical, in radians, as a thing standing
  /// on the land is: a quarter turn carries a front that faces south to face east. One
  /// oval lies in the ring's plane and the other square to it.
  pub turn: f64,
  /// What the gate adds to the picture, as linear red, green and blue: the moon's glow
  /// times how far open the gate stands (`GateLight::color`). A gate that adds nothing is
  /// not drawn.
  pub color: Rgb,
}
