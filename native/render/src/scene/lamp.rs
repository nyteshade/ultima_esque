//! A light that is neither the sun nor the sky.

/// One light that is not the sun, the moon or the sky: a hearth, a candle, a sconce, a
/// street lamp, or the day coming in at a room's opening. It falls off with distance as a
/// three.js point light does (`rules::interiors::room_light::falloff`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
  /// Where it is: meters east of the map's west edge, above sea level and south of its
  /// north edge.
  pub at: [f64; 3],
  /// Its colour, linear red, green and blue, each 0–1.
  pub color: [f64; 3],
  /// How strong it is this frame, as three.js counts a point light's intensity: a hearth
  /// burns at 13, a candle at 1.6, flickering about that.
  pub power: f64,
  /// How far it reaches, in meters: nothing beyond is lit by it.
  pub reach: f64,
  /// The power of the distance its light falls off by.
  pub decay: f64,
  /// The room it lights, as a place in the frame's list of rooms, or `None` for a lamp out
  /// of doors. A lamp lights only the inside of its own room, and one out of doors only
  /// what is out of doors: walls stand between, which nothing else here knows of.
  pub room: Option<usize>,
}
