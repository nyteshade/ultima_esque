//! Keys and mouse turned into free flight.

use render::Camera;

/// Flying speed, in meters per second: 5 tiles a second over 10 m tiles. Same speed as flight
/// in the browser version (`fly: 5` tiles a second in avatar.js).
const FLY_METERS_PER_SECOND: f64 = 50.0;

/// Flying speed with boost held, in meters per second: eight times the plain speed, which
/// crosses the whole 5120 m map in about 13 seconds. The bench route flies at this speed.
pub const BOOST_METERS_PER_SECOND: f64 = 400.0;

/// How far the view turns sideways per unit of raw mouse motion, in radians. Same value as
/// `look.dx * 0.005` in camera.js.
const YAW_PER_MOUSE_UNIT: f64 = 0.005;

/// How far the view tilts per unit of raw mouse motion, in radians. Same value as
/// `look.dy * 0.004` in camera.js.
const PITCH_PER_MOUSE_UNIT: f64 = 0.004;

/// The longest step one frame may fly, in seconds. After a stall (the window was hidden, the
/// machine slept) the next frame would otherwise leap by the whole pause.
const LONGEST_STEP_SECONDS: f64 = 0.1;

/// One of the controls of free flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlyKey {
  /// Along the view (W).
  Forward,
  /// Against the view (S).
  Back,
  /// Sideways to the left (A).
  Left,
  /// Sideways to the right (D).
  Right,
  /// Straight up (Space).
  Up,
  /// Straight down (C).
  Down,
  /// Fly at the boost speed while held (Shift).
  Boost,
}

/// The state of the flight controls: which keys are down and how far the mouse has moved
/// since the last frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlyControls {
  /// [`FlyKey::Forward`] is down.
  forward: bool,
  /// [`FlyKey::Back`] is down.
  back: bool,
  /// [`FlyKey::Left`] is down.
  left: bool,
  /// [`FlyKey::Right`] is down.
  right: bool,
  /// [`FlyKey::Up`] is down.
  up: bool,
  /// [`FlyKey::Down`] is down.
  down: bool,
  /// [`FlyKey::Boost`] is down.
  boost: bool,
  /// Raw mouse motion gathered since the last frame: right, then down.
  mouse: (f64, f64),
}

impl FlyControls {
  /// Notes that a key went down or came up.
  pub fn set(&mut self, key: FlyKey, down: bool) {
    let slot = match key {
      FlyKey::Forward => &mut self.forward,
      FlyKey::Back => &mut self.back,
      FlyKey::Left => &mut self.left,
      FlyKey::Right => &mut self.right,
      FlyKey::Up => &mut self.up,
      FlyKey::Down => &mut self.down,
      FlyKey::Boost => &mut self.boost,
    };

    *slot = down;
  }

  /// Lets go of every key, as when the window loses the keyboard: a key released elsewhere
  /// would otherwise stay down for good.
  pub fn release_all(&mut self) {
    *self = Self {
      mouse: self.mouse,
      ..Self::default()
    };
  }

  /// Adds raw mouse motion: `right` and `down` in the mouse's own units.
  pub fn mouse_moved(&mut self, right: f64, down: f64) {
    self.mouse.0 += right;
    self.mouse.1 += down;
  }

  /// Turns the camera by the mouse motion gathered since the last call and flies it for
  /// `seconds` by the keys that are down. A step longer than a tenth of a second is cut to
  /// that. Opposite keys cancel.
  pub fn apply(&mut self, camera: &mut Camera, seconds: f64) {
    let axis = |positive: bool, negative: bool| {
      f64::from(u8::from(positive)) - f64::from(u8::from(negative))
    };
    let speed = if self.boost {
      BOOST_METERS_PER_SECOND
    } else {
      FLY_METERS_PER_SECOND
    };
    let distance = speed * seconds.clamp(0.0, LONGEST_STEP_SECONDS);
    let (mouse_right, mouse_down) = self.mouse;

    self.mouse = (0.0, 0.0);
    // Mouse to the right turns clockwise; mouse toward the player tilts the view down.
    camera.turn(
      mouse_right * YAW_PER_MOUSE_UNIT,
      -mouse_down * PITCH_PER_MOUSE_UNIT,
    );
    camera.fly(
      axis(self.forward, self.back) * distance,
      axis(self.right, self.left) * distance,
      axis(self.up, self.down) * distance,
    );
  }
}
