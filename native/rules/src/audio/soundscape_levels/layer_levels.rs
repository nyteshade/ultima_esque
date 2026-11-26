//! How loud each continuous layer should be for a scene.
//!
//! Every level here was set by measuring the mix, not by ear: a calm meadow reads about a
//! third as loud as steady rain, and a storm about half as loud again as rain.

use crate::audio::sound_scene::SoundScene;

/// How much of the weather's sound gets in under a roof or underground, 0–1. Same value
/// as `SHELTERED_SHARE` in soundscape-levels.js.
pub const SHELTERED_SHARE: f64 = 0.2;

/// How loud the wind is for each unit of [`WIND_CALM`] plus the wind's strength. Same
/// value as `WIND_LEVEL`.
pub const WIND_LEVEL: f64 = 0.14;

/// Still air is this loud, as a share of what a wind of full strength adds. Same value as
/// `WIND_CALM`.
pub const WIND_CALM: f64 = 0.5;

/// How loud the gusts are at their peak in a wind of full strength. Same value as
/// `GUST_LEVEL`.
pub const GUST_LEVEL: f64 = 0.07;

/// The gusts' filter sits here in still air, in hertz. Same value as `GUST_TUNE`.
pub const GUST_TUNE: f64 = 500.0;

/// How much higher the gusts' filter sits in a wind of full strength, in hertz. Same
/// value as `GUST_TUNE_RISE`.
pub const GUST_TUNE_RISE: f64 = 500.0;

/// How loud the hiss of the hardest rain is. Same value as `RAIN_LEVEL`.
pub const RAIN_LEVEL: f64 = 0.09;

/// How loud the patter of the hardest rain is in the open. Same value as `PATTER_LEVEL`.
pub const PATTER_LEVEL: f64 = 0.035;

/// Rain on the roof: under one the patter is this many times as loud. Same value as
/// `PATTER_ON_ROOF`.
pub const PATTER_ON_ROOF: f64 = 1.5;

/// How loud the surf is beside the sea when its swell stands at 1. Same value as
/// `SURF_LEVEL`.
pub const SURF_LEVEL: f64 = 0.2;

/// How loud the rumble under water is. Same value as `DEEP_LEVEL`.
pub const DEEP_LEVEL: f64 = 0.6;

/// How loud the roar of a fire right beside the listener is. Same value as `FIRE_LEVEL`.
pub const FIRE_LEVEL: f64 = 0.2;

/// How loud each continuous layer should be, 0–1. The layers ease toward these levels;
/// they do not jump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerLevels {
  /// Loudness of the wind's rush.
  pub wind: f64,
  /// Loudness of the gusts.
  pub gust: f64,
  /// Loudness of the rain's hiss.
  pub rain: f64,
  /// Loudness of the drops.
  pub patter: f64,
  /// Loudness of the surf.
  pub surf: f64,
  /// Loudness of the rumble under water.
  pub deep: f64,
  /// Loudness of the fire's roar.
  pub fire: f64,
}

/// How much of the weather's sound reaches the listener, 0–1: all of it in the open,
/// [`SHELTERED_SHARE`] under a roof or underground, and none under the sea, which drowns
/// everything but its own rumble. The wind, the rain, the surf and the thunder
/// ([`crate::audio::thunder_level`]) are all heard at this share. Mirrors `weatherShare`.
#[must_use]
pub fn weather_share(scene: &SoundScene) -> f64 {
  let dry = if scene.underwater { 0.0 } else { 1.0 };
  let open = if scene.sheltered {
    SHELTERED_SHARE
  } else {
    1.0
  };

  dry * open
}

/// Works out how loud each continuous layer should be for what there is to hear. `swell`
/// is how high the surf's swell stands ([`super::sea_swell`]) and `swing` how far into a
/// gust the wind is ([`super::gust_swing`]).
#[must_use]
pub fn layer_levels(scene: &SoundScene, swell: f64, swing: f64) -> LayerLevels {
  let share = weather_share(scene);
  let dry = if scene.underwater { 0.0 } else { 1.0 };
  let on_roof = if scene.sheltered { PATTER_ON_ROOF } else { 1.0 };

  LayerLevels {
    wind: WIND_LEVEL * share * (WIND_CALM + scene.wind),
    gust: GUST_LEVEL * share * scene.wind * swing,
    rain: RAIN_LEVEL * scene.rain * share,
    // The drops are not muffled by a roof: they are louder on one.
    patter: PATTER_LEVEL * scene.rain * dry * on_roof,
    surf: SURF_LEVEL * scene.surf * share * swell,
    deep: if scene.underwater { DEEP_LEVEL } else { 0.0 },
    fire: FIRE_LEVEL * scene.fire,
  }
}

/// Where the gusts' filter should sit, in hertz: higher the harder it blows. `wind` is
/// how windy it is where the listener is, 0–1.
#[must_use]
pub fn gust_tune(wind: f64) -> f64 {
  GUST_TUNE + GUST_TUNE_RISE * wind
}
