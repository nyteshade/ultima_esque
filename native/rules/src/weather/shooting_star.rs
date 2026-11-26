//! Shooting stars: when one crosses the sky, where it starts, which way it runs, and how
//! bright it is on the way. Mirrors `renderer/weather/shooting-star.js`.

use world::js_number::{cos, sin};

use crate::frame_step::frame_length;

/// How far away a shooting star is drawn, in meters. Same value as `STAR_REACH` in
/// shooting-star.js.
pub const STAR_REACH: f64 = 2900.0;

/// How long one takes to cross its piece of sky, in seconds. Same value as `STAR_LIFE`.
pub const STAR_LIFE: f64 = 0.75;

/// The sky must be darker and clearer than this, 0–1, for shooting stars to be seen. Same
/// value as `NIGHT_FROM`.
pub const NIGHT_FROM: f64 = 0.5;

/// How long the first is in coming, in seconds of night. Same value as `FIRST_STAR_WAIT`.
pub const FIRST_STAR_WAIT: f64 = 8.0;

/// The shortest wait from one to the next, in seconds of night. Same value as
/// `STAR_WAIT`.
pub const STAR_WAIT: f64 = 14.0;

/// How much longer than [`STAR_WAIT`] the wait can be, in seconds. Same value as
/// `STAR_WAIT_RANGE`.
pub const STAR_WAIT_RANGE: f64 = 50.0;

/// The lowest up the sky one starts, in radians above the horizon. Same value as `LIFT`.
const LIFT: f64 = 0.45;

/// How much higher than [`LIFT`] one can start, in radians. Same value as `LIFT_RANGE`.
const LIFT_RANGE: f64 = 0.6;

/// The least angle between the bearing one starts on and the way it runs over the
/// ground, to either side, in radians. Same value as `SWERVE`.
const SWERVE: f64 = 0.9;

/// How much more than [`SWERVE`] that angle can be, in radians. Same value as
/// `SWERVE_RANGE`.
const SWERVE_RANGE: f64 = 0.8;

/// How steeply it runs downward: the upward part of its heading, before the heading is
/// made a unit vector. Same value as `DIP`.
const DIP: f64 = -0.55;

/// How far it runs in its life, in meters. Same value as `STAR_RUN`.
pub const STAR_RUN: f64 = 520.0;

/// How long the streak is drawn, in meters. Same value as `STREAK_LENGTH`.
pub const STREAK_LENGTH: f64 = 210.0;

/// How thick the streak is drawn, in meters. Same value as `STREAK_WIDTH`.
pub const STREAK_WIDTH: f64 = 3.6;

/// How much of its light the streak adds to the picture when it is brightest, half way.
/// Same value as `STREAK_OPACITY`.
pub const STREAK_OPACITY: f64 = 0.9;

/// A draw below this runs the streak to one side of its bearing, and one above to the
/// other. Same value as the `0.5` in `random() < 0.5`.
const EITHER_SIDE: f64 = 0.5;

/// A whole turn, in radians. Same value as `Math.PI * 2`.
const TURN: f64 = std::f64::consts::PI * 2.0;

/// How dark and clear the sky is, for shooting stars, 0–1: `day` is how much it is day,
/// 0–1, `cover` how much of the sky cloud hides, 0–1, and `hidden` true under a roof or
/// under ground.
#[must_use]
pub fn starry_night(day: f64, cover: f64, hidden: bool) -> f64 {
  if hidden {
    0.0
  } else {
    (1.0 - day) * (1.0 - cover)
  }
}

/// The streak of a shooting star as it is in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShootingStar {
  /// Whether a streak is in the sky.
  pub visible: bool,
  /// Where it started, in meters from the eye: east, up, south.
  pub start: [f64; 3],
  /// Its whole run, from start to end, in meters, the same way. The streak lies along it.
  pub path: [f64; 3],
  /// How much of its run it has made, 0–1.
  pub done: f64,
  /// How much of its light it adds to the picture now.
  pub opacity: f64,
}

impl ShootingStar {
  /// Where the middle of the streak is now, in meters, for an eye at `eye`, in meters
  /// east, up and south.
  #[must_use]
  pub fn place(&self, eye: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = eye;
    let [start_x, start_y, start_z] = self.start;
    let [path_x, path_y, path_z] = self.path;

    [
      x + start_x + path_x * self.done,
      y + start_y + path_y * self.done,
      z + start_z + path_z * self.done,
    ]
  }
}

/// Shooting stars: now and then on a clear night, a short bright streak crosses part of
/// the sky and is gone. Mirrors `createShootingStars`.
#[derive(Debug, Clone, PartialEq)]
pub struct ShootingStars {
  /// How long ago the last streak started, in seconds.
  age: f64,
  /// How long until the next, in seconds of night.
  wait: f64,
  /// Where the last streak started, in meters from the eye.
  start: [f64; 3],
  /// The last streak's whole run, in meters.
  path: [f64; 3],
}

impl Default for ShootingStars {
  fn default() -> Self {
    Self::new()
  }
}

impl ShootingStars {
  /// No streak yet.
  #[must_use]
  pub const fn new() -> Self {
    Self {
      age: STAR_LIFE,
      wait: FIRST_STAR_WAIT,
      start: [0.0; 3],
      path: [0.0; 3],
    }
  }

  /// Moves on by a frame of `dt` seconds, as [`frame_length`] takes it, under a sky `night` dark and clear, 0–1
  /// ([`starry_night`]), and gives the streak as it is now. `random` is a source of
  /// numbers from 0 up to but not 1, as `Math.random` is; a new streak draws from it five
  /// times: its bearing, its height, which side it runs to, by how much, and the wait to
  /// the next.
  pub fn update(&mut self, dt: f64, night: f64, random: &mut impl FnMut() -> f64) -> ShootingStar {
    let dark = night > NIGHT_FROM;
    let step = frame_length(dt);

    self.age += step;
    self.wait -= step * if dark { 1.0 } else { 0.0 };

    if self.wait <= 0.0 && self.age >= STAR_LIFE {
      let turn = random() * TURN;
      let lift = LIFT + random() * LIFT_RANGE;
      let side = if random() < EITHER_SIDE { 1.0 } else { -1.0 };
      let fall = turn + side * (SWERVE + random() * SWERVE_RANGE);
      // It starts somewhere well up the sky and runs downward and across.
      let heading = [cos(fall), DIP, sin(fall)];
      let [across, down, along] = heading;
      let length = (across * across + down * down + along * along).sqrt();
      // `length || 1` in the JavaScript: a heading of no length is left as it is.
      let scale = 1.0
        / if length == 0.0 || length.is_nan() {
          1.0
        } else {
          length
        };

      self.start =
        [cos(turn) * cos(lift), sin(lift), sin(turn) * cos(lift)].map(|part| part * STAR_REACH);
      self.path = heading.map(|part| part * scale * STAR_RUN);
      self.age = 0.0;
      self.wait = STAR_WAIT + random() * STAR_WAIT_RANGE;
    }

    let done = self.age / STAR_LIFE;

    ShootingStar {
      visible: self.age < STAR_LIFE && dark,
      start: self.start,
      path: self.path,
      done,
      opacity: sin(done * std::f64::consts::PI) * STREAK_OPACITY,
    }
  }
}
