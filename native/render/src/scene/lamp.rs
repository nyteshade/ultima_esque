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
  /// How large the light's source is, as the radius of a ball, in meters: a candle's flame
  /// a centimeter or two, a hearth's fire a quarter meter, the day at a doorway half the
  /// doorway. Its light falls off as from a ball that size, not from a point, so a wall
  /// beside it is lit brightly but never to a burnt-out spot.
  pub radius: f64,
  /// How wide and how tall the flame it comes from is, in meters, standing on `at`: a
  /// candle's about 1 by 3.5 centimeters, a hearth's fire the width of its bed. Zero for a
  /// light with no flame to show (the day at a doorway). The picture draws the flame there
  /// (`flame/`).
  pub flame: [f64; 2],
  /// The room it lights, as a place in the frame's list of rooms, or `None` for a lamp out
  /// of doors. A lamp lights only the inside of its own room, and one out of doors only
  /// what is out of doors: walls stand between, which nothing else here knows of.
  pub room: Option<usize>,
  /// The way the light shines, for a light that comes in through an opening: the day at a
  /// window or a door, which lights the room before it and not the wall it is in. Its
  /// light falls off with the cosine of the angle from this way, as from a lit panel, and
  /// none goes behind it. `None` for a flame or a lamp, which shines all round.
  pub facing: Option<[f64; 3]>,
  /// True for the light a lit window throws into the street. Such a lamp yields to every
  /// other when the frame's list fills up: a street lamp or a carried lantern lights the
  /// way, and a window only brightens the wall it is in.
  pub window: bool,
}
