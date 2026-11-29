//! What one lamp adds to a surface, as `lamps_on` in `render/src/scene/glossy.wgsl` adds
//! it: the same figures, in plain Rust, so that a test can reckon a lamp's pool on the
//! paving without a GPU.

use crate::interiors::room_light::NEAREST_FALLOFF;

/// The nearest a lamp is taken to be from what it lights, in meters, for its direction: a
/// millimeter. Same value as `LAMP_NEAREST_METERS` in `render/src/scene/gloss.rs`.
pub const NEAREST_METERS: f64 = 0.001;

/// One lamp, as the shader reads it (`Lamp` in `render/src/scene/frame.wgsl`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LampLight {
  /// Where it is, in meters east, up and south.
  pub at: [f64; 3],
  /// What a matt white surface facing it one meter off sends back before it falls off:
  /// its colour times its strength over pi.
  pub light: [f64; 3],
  /// How far it reaches, in meters.
  pub reach: f64,
  /// The power of the distance its light falls off by.
  pub decay: f64,
  /// The radius of its source, as a ball, in meters.
  pub radius: f64,
}

/// What `lamp` adds to a matt white surface at `position` facing along the unit normal
/// `normal`, as `lamps_on` adds it: nothing beyond its reach or behind the surface, and
/// otherwise its light times the falloff, softened to nothing at the reach and measured
/// from a ball of the source's radius rather than a point. The highlight is left out: a
/// matt surface has none worth counting.
#[must_use]
pub fn lamp_on(lamp: &LampLight, position: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
  let toward = [
    lamp.at[0] - position[0],
    lamp.at[1] - position[1],
    lamp.at[2] - position[2],
  ];
  let squared = toward[0] * toward[0] + toward[1] * toward[1] + toward[2] * toward[2];

  if squared >= lamp.reach * lamp.reach {
    return [0.0; 3];
  }

  let distance = squared.sqrt();
  let length = distance.max(NEAREST_METERS);
  let facing = (normal[0] * toward[0] + normal[1] * toward[1] + normal[2] * toward[2]) / length;

  if facing <= 0.0 {
    return [0.0; 3];
  }

  // The shader's own sum: the inverse power of the distance from a ball of the source's
  // radius, softened to nothing at the reach.
  let share = distance / lamp.reach;
  let soft = (1.0 - share * share * share * share).clamp(0.0, 1.0);
  let spread = (squared + lamp.radius * lamp.radius).powf(lamp.decay * 0.5);
  let falls = soft * soft / spread.max(NEAREST_FALLOFF);

  [0, 1, 2].map(|channel| lamp.light[channel] * falls * facing)
}

/// What every lamp of `lamps` adds to a matt white surface at `position` facing along
/// `normal`, summed as `lamps_on` sums them.
#[must_use]
pub fn lamps_on(lamps: &[LampLight], position: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
  lamps.iter().fold([0.0; 3], |sum, lamp| {
    let one = lamp_on(lamp, position, normal);

    [sum[0] + one[0], sum[1] + one[1], sum[2] + one[2]]
  })
}

/// The brightness of a colour, as the eye weighs its channels.
#[must_use]
pub fn brightness(color: [f64; 3]) -> f64 {
  color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722
}
