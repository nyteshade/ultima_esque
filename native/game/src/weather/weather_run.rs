//! The weather of one run, stepped frame by frame.

use rules::atmosphere::{Air, Conditions};
use rules::daylight::Daylight;
use rules::frame_step::{LONGEST_STEP, frame_length};
use rules::water_surface::SurfaceState;
use rules::weather::{
  Bolt, FallKind, Falling, Lightning, Rainfall, ShootingStar, ShootingStars, ShownDrop, TURN,
  Weather, WeatherKind, showers_after, starry_night, what_falls,
};
use rules::wet_ground::wetness_after;
use world::rng::Mulberry32;

use super::strike::Strike;
use super::weather_now::WeatherNow;
use crate::options::WeatherOptions;
use crate::standpoint::Standpoint;

/// Seed of every draw the weather of a run makes: when it turns and to what, when
/// lightning strikes and the path of each bolt, when a shooting star crosses and where.
/// Any seed does; a fixed one gives every screenshot and bench of the same options the
/// same weather.
const WEATHER_SEED: u32 = 1867;

/// How many turns of the weather it is given to settle into the kind asked for before the
/// run begins: each turn leaves e^-3 of the gap (`rules::weather::TURN_PACE`), so after
/// four there is e^-12, six parts in a million, left. Shorter than the shortest spell
/// (`rules::weather::SPELL`, 150 s), so it has not turned by itself by then. The sound
/// hears this weather; it has none of its own.
const SETTLING_TURNS: f64 = 4.0;

/// The step the weather settles and is run ahead in, in seconds: the longest a frame is
/// taken to last, which is the step a long wait is cut into in any case.
const AHEAD_STEP: f64 = LONGEST_STEP;

/// The place of `kind` in `WeatherKind::ALL`, which is the order `next` steps through.
fn place_of(kind: WeatherKind) -> usize {
  WeatherKind::ALL
    .iter()
    .position(|each| *each == kind)
    .unwrap_or(0)
}

/// The weather of one run: the rules' [`Weather`] and everything it brings, stepped frame
/// by frame as the browser version's atmosphere steps them: the lightning and its bolts,
/// shooting stars, the memory of a shower that a rainbow needs, the drops round the eye
/// and how wet the ground is. The window, a screenshot and a bench each keep one, and draw
/// what it gives ([`WeatherRun::now`], [`WeatherRun::scene`]); the sound hears its thunder
/// ([`WeatherRun::thunder`]).
#[derive(Debug, Clone)]
pub struct WeatherRun {
  /// The weather's state.
  weather: Weather,
  /// Whether its measures stand still (`--weather-hold`).
  hold: bool,
  /// Whether it is drawn (`--no-weather` says not).
  pub(super) drawn: bool,
  /// The weather's measures as the last step left them.
  pub(super) conditions: Conditions,
  /// When lightning strikes and how its flash dies.
  lightning: Lightning,
  /// How bright the flash is, 0–1.
  pub(super) flash: f64,
  /// The delay before the thunder of a strike in the last step, in seconds.
  thunder: Option<f64>,
  /// The bolt of the last strike, if there has been one.
  pub(super) strike: Option<Strike>,
  /// When shooting stars cross.
  stars: ShootingStars,
  /// The shooting star as the last step left it; `None` before the first step.
  pub(super) star: Option<ShootingStar>,
  /// How much rain is in the air somewhere in view, 0–1 (`showers_after`).
  pub(super) showers: f64,
  /// Every drop in its box round the eye.
  rainfall: Rainfall,
  /// The drops that show, as the last step left them.
  pub(super) drops: Vec<ShownDrop>,
  /// What falls and how hard.
  pub(super) falling: Falling,
  /// How wet the ground is, 0–1.
  pub(super) wetness: f64,
  /// The weather's clock, in seconds.
  pub(super) seconds: f64,
  /// Where the last step was seen from.
  pub(super) at: Option<Standpoint>,
  /// The draws.
  random: Mulberry32,
}

impl WeatherRun {
  /// The weather `options` ask for, settled into its kind as it is where the run begins
  /// (`at`: in dry country rain is spared), and turning toward `--weather-then` if that is
  /// given. Settled means as if it had been so for a while: the ground is as wet as the
  /// rain leaves it, and a shower is in the air while it rains.
  #[must_use]
  pub fn new(options: &WeatherOptions, at: &Standpoint) -> Self {
    let dry = at.dry;
    let mut random = Mulberry32::new(WEATHER_SEED);
    let mut weather = Weather::new();
    let start = place_of(options.start);
    let kinds = WeatherKind::ALL.len();

    // The rules' weather starts clear and is stepped kind by kind, as the browser's T key
    // steps it.
    for _ in 0..start {
      weather.next(&mut || random.next_f64());
    }

    let mut settled = 0.0;
    let mut conditions = weather.conditions();

    while settled < TURN * SETTLING_TURNS {
      conditions = weather.update(AHEAD_STEP, dry, &mut || random.next_f64());
      settled += AHEAD_STEP;
    }

    if let Some(then) = options.then {
      for _ in 0..(place_of(then) + kinds - start) % kinds {
        weather.next(&mut || random.next_f64());
      }
    }

    Self {
      weather,
      hold: options.hold,
      drawn: options.drawn,
      conditions,
      lightning: Lightning::new(),
      flash: 0.0,
      thunder: None,
      strike: None,
      stars: ShootingStars::new(),
      star: None,
      showers: conditions.fall,
      rainfall: Rainfall::new(),
      drops: Vec::new(),
      falling: Falling {
        kind: FallKind::Rain,
        amount: 0.0,
      },
      wetness: if at.freezing { 0.0 } else { conditions.fall },
      seconds: 0.0,
      at: Some(*at),
      random,
    }
  }

  /// Turns toward the following kind of weather, as the browser's T key does: it eases
  /// there over a turn (`rules::weather::TURN`) and lasts a spell of its own.
  pub fn next(&mut self) {
    let random = &mut self.random;

    self.weather.next(&mut || random.next_f64());
  }

  /// What the weather is doing now, for the light and the haze.
  #[must_use]
  pub fn now(&self) -> WeatherNow {
    WeatherNow {
      conditions: self.conditions,
      flash: self.flash,
    }
  }

  /// The delay before the thunder of a strike in the last step should be heard, in
  /// seconds (`rules::weather::Flash::thunder`); `None` when lightning did not strike.
  #[must_use]
  pub fn thunder(&self) -> Option<f64> {
    self.thunder
  }

  /// What the weather does to the sea's surface: rain roughens it and the wind breaks it
  /// white, as the browser version tells its water (`water.update`); snow leaves it be.
  #[must_use]
  pub fn surface(&self) -> SurfaceState {
    let freezing = self.at.is_some_and(|at| at.freezing);

    SurfaceState::under(
      if freezing { 0.0 } else { self.conditions.fall },
      self.conditions.wind,
    )
  }

  /// One line saying what the weather is doing, for a screenshot's or a bench's output:
  /// its name and measures, the flash and where the last bolt fell (as a compass bearing
  /// from where it was struck, 0 north and 90 east), a shooting star, and how wet the
  /// ground is.
  #[must_use]
  pub fn describe(&self) -> String {
    let conditions = &self.conditions;
    let bolt = self.strike.as_ref().map_or_else(
      || "no strike yet".to_owned(),
      |strike| {
        // The rule's bearing is 0 to the south and a quarter turn to the east.
        let compass =
          (std::f64::consts::PI - strike.bolt.bearing).rem_euclid(std::f64::consts::TAU);

        format!(
          "the last bolt {:.0} m off on a bearing of {:.0} degrees",
          strike.bolt.away,
          compass.to_degrees()
        )
      },
    );
    let star = match self.star {
      Some(star) if star.visible => {
        let [east, up, south] = star.start;

        format!(
          "a shooting star {:.0}% across, from a bearing of {:.0} degrees, {:.0} degrees up",
          star.done * 100.0,
          east.atan2(-south).to_degrees().rem_euclid(360.0),
          up.atan2(east.hypot(south)).to_degrees()
        )
      }
      _ => "no shooting star".to_owned(),
    };

    format!(
      "weather: {} (cover {:.2}, gray {:.2}, fall {:.2}, wind {:.2}, storm {:.2}); {} falling \
       {:.2}; flash {:.2}, {bolt}; {star}; ground {:.2} wet; clock {:.1} s",
      self.name(),
      conditions.cover,
      conditions.gray,
      conditions.fall,
      conditions.wind,
      conditions.storm,
      self.falling.kind.name(),
      self.falling.amount,
      self.flash,
      self.wetness,
      self.seconds
    )
  }

  /// What the weather calls itself (`rules::weather::Weather::name`).
  #[must_use]
  pub fn name(&self) -> &'static str {
    self.weather.name()
  }

  /// Moves the weather on by a frame of `dt` seconds, as `frame_length` takes it, seen
  /// from `at` under `daylight` with the eye at `eye` (meters east, up and south): the
  /// weather eases and may turn (unless held), lightning may strike and lay a bolt round
  /// the eye, a shooting star may cross, the drops fall round the eye, and the ground soaks
  /// or dries. Under the sea or under a roof no rain falls and nothing shows in the sky,
  /// as the browser version's atmosphere is told the sky is `hidden`.
  pub fn step(&mut self, dt: f64, at: &Standpoint, daylight: &Daylight, eye: [f64; 3]) {
    let random = &mut self.random;
    let hidden = at.under_sea || at.under_roof;

    self.seconds += frame_length(dt);

    if !self.hold {
      self.conditions = self.weather.update(dt, at.dry, &mut || random.next_f64());
    }

    let conditions = self.conditions;
    let flash = self
      .lightning
      .update(dt, conditions.storm, &mut || random.next_f64());

    self.flash = flash.brightness;
    self.thunder = flash.thunder;

    if let Some(delay) = flash.thunder {
      let bolt = Bolt::lay(delay, &mut || random.next_f64());
      let foot = bolt.foot(eye);

      self.strike = Some(Strike { bolt, foot });
    }

    self.star = Some(self.stars.update(
      dt,
      starry_night(daylight.day, conditions.cover, hidden),
      &mut || random.next_f64(),
    ));
    self.showers = showers_after(self.showers, conditions.fall, dt);

    let dust = Air::under(daylight, &conditions, self.flash, at.dry).dust;

    self.falling = what_falls(conditions.fall, dust, at.freezing, hidden);
    self.drops.clear();
    self.drops.extend_from_slice(self.rainfall.update(
      dt,
      eye,
      self.falling.kind,
      self.falling.amount,
      conditions.wind,
    ));
    // Snow does not wet the ground, as `chunks.update` in main.js is told no rain where
    // it is freezing.
    self.wetness = wetness_after(
      self.wetness,
      if at.freezing { 0.0 } else { conditions.fall },
      dt,
    );
    self.at = Some(*at);
  }

  /// Runs the weather on by `seconds`, seen from `at` under `daylight` with the eye at
  /// `eye`, in steps of the longest a frame is taken to last: for a picture or a bench
  /// that begins with the weather already some way on (`--weather-seconds`).
  pub fn run_ahead(&mut self, seconds: f64, at: &Standpoint, daylight: &Daylight, eye: [f64; 3]) {
    let mut left = seconds;

    while left > 0.0 {
      let step = left.min(AHEAD_STEP);

      self.step(step, at, daylight, eye);
      left -= step;
    }
  }
}
