//! Which way the wind blows. Mirrors `renderer/weather/wind.js`.

/// A direction over the ground: how far east and how far south one step along it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
  /// The part toward the east.
  pub x: f64,
  /// The part toward the south.
  pub z: f64,
}

/// The way the wind blows across the world, as a unit vector on the ground (to three
/// places). Read by everything the wind carries: the cloud pattern and its shadows
/// ([`super::cloud_lookup`]), rain, snow and dust ([`super::Rainfall`]), and outside this
/// folder chimney smoke, falling leaves, dust puffs and the white horses on the sea. How
/// hard it blows is the weather's `wind`, 0–1. Same value as `DOWNWIND` in wind.js.
pub const DOWNWIND: Wind = Wind { x: 0.936, z: 0.351 };
