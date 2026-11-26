//! How each surface sounds underfoot.
//!
//! Every level here was set by measuring the mix, not by ear: a calm meadow reads about a
//! third as loud as steady rain, and a storm about half as loud again as rain.

use crate::audio::filter_shape::FilterShape;
use crate::audio::noise_plan::BurstShape;
use crate::audio::underfoot::Underfoot;

/// A step on grass: a soft, broad swish. Same values as `STEPS.grass` in
/// soundscape-events.js.
const GRASS: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 900.0,
  q: Some(0.6),
  level: 0.18,
  seconds: 0.12,
};

/// A step on bare earth: lower and a little louder. Same values as `STEPS.dirt`.
const DIRT: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 600.0,
  q: Some(0.7),
  level: 0.23,
  seconds: 0.1,
};

/// A step on sand: a quiet hiss. Same values as `STEPS.sand`.
const SAND: BurstShape = BurstShape {
  filter: FilterShape::Highpass,
  frequency: 1800.0,
  q: Some(0.4),
  level: 0.13,
  seconds: 0.14,
};

/// A step on snow: a high creak that lingers. Same values as `STEPS.snow`.
const SNOW: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 2400.0,
  q: Some(1.6),
  level: 0.18,
  seconds: 0.16,
};

/// A step on stone: a sharp, short tap. Same values as `STEPS.stone`.
const STONE: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 1500.0,
  q: Some(2.2),
  level: 0.29,
  seconds: 0.07,
};

/// A step on boards: a low, ringing knock, the loudest. Same values as `STEPS.wood`.
const WOOD: BurstShape = BurstShape {
  filter: FilterShape::Bandpass,
  frequency: 420.0,
  q: Some(3.0),
  level: 0.36,
  seconds: 0.09,
};

/// A step in water: a long, dull splash. Same values as `STEPS.water`.
const WATER: BurstShape = BurstShape {
  filter: FilterShape::Lowpass,
  frequency: 700.0,
  q: Some(0.5),
  level: 0.25,
  seconds: 0.3,
};

/// How a surface sounds underfoot: the burst of noise one step on it is. `STEPS` in
/// soundscape-events.js.
#[must_use]
pub fn step_shape(surface: Underfoot) -> BurstShape {
  match surface {
    Underfoot::Grass => GRASS,
    Underfoot::Dirt => DIRT,
    Underfoot::Sand => SAND,
    Underfoot::Snow => SNOW,
    Underfoot::Stone => STONE,
    Underfoot::Wood => WOOD,
    Underfoot::Water => WATER,
  }
}
