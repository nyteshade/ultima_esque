//! The weather: what it is now, what it is turning into, and when it next changes.
//! Mirrors `createWeather` in `renderer/weather/weather.js`.

use world::js_number::exp;

use super::weather_kind::WeatherKind;
use crate::atmosphere::Conditions;
use crate::frame_step::frame_length;

/// How long one kind of weather lasts before it changes by itself, in seconds: the
/// shortest and the longest. Same values as `SPELL` in weather.js.
pub const SPELL: [f64; 2] = [150.0, 320.0];

/// How long it takes one kind of weather to turn into the next, in seconds. Same value as
/// `TURN`.
pub const TURN: f64 = 9.0;

/// How fast the weather closes the gap to the new kind: what is left of the gap falls by
/// e (to 37 in 100) this many times in one [`TURN`], so after a turn 5 in 100 is left
/// (`exp(-3)`), which no eye sees. Same value as `TURN_PACE`.
pub const TURN_PACE: f64 = 3.0;

/// How much of the gap to the new kind one frame of `step` seconds closes: 0 for a frame
/// of no length, toward 1 for a very long one. It is `1 - exp(-step / TURN * TURN_PACE)`,
/// which leaves the same weather after the same time however many frames the time was cut
/// into. Mirrors `turnShare`; goes through `Math.exp`.
#[must_use]
pub fn turn_share(step: f64) -> f64 {
  1.0 - exp(-step / TURN * TURN_PACE)
}

/// How likely each kind is when the weather changes by itself. A draw from 0 up to 1
/// picks the first kind whose figure it falls below, in the order of
/// [`WeatherKind::ALL`]; fog takes what is left. So clear comes 45 times in 100, cloud
/// 27, rain 15, a storm 7 and fog 6. Same values as `ODDS`.
pub const ODDS: [f64; 4] = [0.45, 0.72, 0.87, 0.94];

/// How much of the way back to clear the driest country pulls every measure but the
/// wind. Same value as `DRY_SPARES`.
pub const DRY_SPARES: f64 = 0.88;

/// Country drier than this, 0–1, calls weather that would bring rain a dry wind. Same
/// value as `PARCHED_FROM`.
pub const PARCHED_FROM: f64 = 0.6;

/// What weather that would bring rain is called in parched country. Same text as in
/// `name` of weather.js.
pub const DRY_WIND: &str = "dry wind";

/// Picks the kind of weather that follows when it changes by itself, from a draw `pick`
/// from 0 up to but not 1. A draw that is not a number gives fog, as `kindFor` does.
#[must_use]
pub fn kind_for(pick: f64) -> WeatherKind {
  ODDS
    .iter()
    .zip(WeatherKind::ALL)
    .find(|&(&below, _)| pick < below)
    .map_or(WeatherKind::Fog, |(_, kind)| kind)
}

/// The weather. It never switches at once: every measure eases toward the new kind, so
/// cloud builds, the light fails and the rain comes on over several seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
  /// The conditions right now. Read by nearly everything out of doors: the air and its
  /// haze (`cover`, `gray`, `sun`, `ambient`, `visibility`), the clouds and their shadows
  /// (`cover`, `gray`), rain, snow and blown dust (`fall`, `wind`), lightning (`storm`),
  /// the sea's surface and the foliage (`wind`), the sounds, and the people who go in
  /// when it rains (`fall`, through [`super::outlook`]).
  now: Conditions,
  /// The kind the weather is turning into.
  heading: WeatherKind,
  /// How arid the country was at the last update, 0–1.
  parched: f64,
  /// How long until the weather changes by itself, in seconds.
  timer: f64,
}

impl Default for Weather {
  fn default() -> Self {
    Self::new()
  }
}

impl Weather {
  /// Clear weather, with the shortest spell to run before it changes.
  #[must_use]
  pub const fn new() -> Self {
    Self {
      now: Conditions::CLEAR,
      heading: WeatherKind::Clear,
      parched: 0.0,
      timer: SPELL[0],
    }
  }

  /// The conditions as the last update left them.
  #[must_use]
  pub const fn conditions(&self) -> Conditions {
    self.now
  }

  /// What the weather calls itself: the kind it is turning into, or a dry wind where that
  /// kind would bring rain and the country is parched.
  #[must_use]
  pub fn name(&self) -> &'static str {
    if self.parched > PARCHED_FROM && self.heading.conditions().fall > 0.0 {
      DRY_WIND
    } else {
      self.heading.name()
    }
  }

  /// Steps to the following kind of weather and draws how long it lasts. `random` is a
  /// source of numbers from 0 up to but not 1, as `Math.random` is.
  pub fn next(&mut self, random: &mut impl FnMut() -> f64) {
    self.heading = self.heading.following();
    self.timer = spell(random);
  }

  /// Advances the weather by a frame of `dt` seconds, as [`frame_length`] takes it, and
  /// gives the conditions right now.
  /// `dry` is how arid the country here is, 0–1: rain rarely reaches dry country, where
  /// the same weather arrives as wind and a little high cloud. `random` is drawn from
  /// twice when a spell runs out, for the new kind and for how long it lasts.
  pub fn update(&mut self, dt: f64, dry: f64, random: &mut impl FnMut() -> f64) -> Conditions {
    // This frame still eases toward the kind the weather was heading for when it began.
    let target = self.heading.conditions();
    let clear = Conditions::CLEAR;
    let spared = dry * DRY_SPARES;

    self.parched = dry;

    let step = frame_length(dt);
    let ease = turn_share(step);

    self.timer -= step;

    if self.timer <= 0.0 {
      self.heading = kind_for(random());
      self.timer = spell(random);
    }

    let eased = |now: f64, target: f64, clear: f64| {
      let wanted = target + (clear - target) * spared;

      now + (wanted - now) * ease
    };
    let now = self.now;

    self.now = Conditions {
      cover: eased(now.cover, target.cover, clear.cover),
      gray: eased(now.gray, target.gray, clear.gray),
      sun: eased(now.sun, target.sun, clear.sun),
      ambient: eased(now.ambient, target.ambient, clear.ambient),
      visibility: eased(now.visibility, target.visibility, clear.visibility),
      fall: eased(now.fall, target.fall, clear.fall),
      // The wind is spared nothing: dry country gets all of it.
      wind: now.wind + (target.wind - now.wind) * ease,
      storm: eased(now.storm, target.storm, clear.storm),
    };

    self.now
  }
}

/// Draws how long a kind of weather lasts, in seconds, between the ends of [`SPELL`].
fn spell(random: &mut impl FnMut() -> f64) -> f64 {
  SPELL[0] + random() * (SPELL[1] - SPELL[0])
}
