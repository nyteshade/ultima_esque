//! The player at the controls: the avatar, its camera, and the free camera.

use render::Camera;
use rules::Look;
use rules::avatar::AvatarInput;
use rules::day_clock::DayClock;
use rules::frame_step::frame_length;

use super::controls::{Command, HeldKeys, Key, KeyBindings};
use super::fly_controls::{FlyControls, FlyKey};
use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::land::MoverKey;
use crate::player::Player;

/// How many pixels of scroll a browser reports for one notch of a mouse wheel (`deltaY`,
/// as Chrome gives it), which is the unit the camera's zoom is written in. A wheel that
/// reports lines is scaled by it.
pub(super) const WHEEL_PIXELS_PER_LINE: f64 = 100.0;

/// The player's side of the window: what is held, what was pressed, and the two cameras.
pub(super) struct PlayerPilot {
  /// The avatar and the camera that follows it.
  player: Player,
  /// Which movement keys are down.
  held: HeldKeys,
  /// Turns key presses into commands.
  bindings: KeyBindings,
  /// The free camera's keys and mouse.
  fly: FlyControls,
  /// The free camera, while it is the one in use. `None` while the avatar's is.
  free_camera: Option<Camera>,
  /// Pointer movement and scroll gathered since the last frame, for the avatar's camera.
  look: Look,
}

impl PlayerPilot {
  /// A player at the controls. With a `free_camera` the run starts in free flight from it.
  pub(super) fn new(player: Player, free_camera: Option<Camera>) -> Self {
    Self {
      player,
      held: HeldKeys::default(),
      bindings: KeyBindings::default(),
      fly: FlyControls::default(),
      free_camera,
      look: Look::default(),
    }
  }

  /// Tells the avatar's camera the picture's shape: `aspect` is its width over its height.
  pub(super) fn resize(&mut self, aspect: f64) {
    self.player.resize(aspect);
  }

  /// Tells the avatar the hour and the day, which the gates at the waystones open by.
  pub(super) fn keep_time(&mut self, clock: DayClock) {
    self.player.keep_time(clock);
  }

  /// How far open each door near the avatar stands, 0-1 of its swing.
  pub(super) fn doors_open(&self) -> Vec<(MoverKey, f64)> {
    self.player.doors_open()
  }

  /// The avatar and its camera, to be moved or asked what E does.
  pub(super) fn player_mut(&mut self) -> &mut Player {
    &mut self.player
  }

  /// The avatar and its camera, for those who only look: the sound listens from it.
  pub(super) fn player(&self) -> &Player {
    &self.player
  }

  /// Notes that a key went down or came up, for both cameras. `pressed` is true for the
  /// first event of a press and false for a release or a repeat; `now_milliseconds` is the
  /// program's clock, for telling a double tap. Returns the command a press asks of the
  /// window rather than of the avatar and its cameras (hiding the text on screen), for the
  /// window to carry out; `None` for every other key.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] if a landing cannot read the world.
  pub(super) fn key(
    &mut self,
    key: Option<Key>,
    fly_key: Option<FlyKey>,
    down: bool,
    pressed: bool,
    now_milliseconds: f64,
  ) -> Result<Option<Command>, GameError> {
    if let Some(fly_key) = fly_key {
      self.fly.set(fly_key, down);
    }

    let Some(key) = key else {
      return Ok(None);
    };

    self.held.set(key, down);

    if !pressed {
      return Ok(None);
    }

    match self.bindings.pressed(key, now_milliseconds) {
      Some(Command::Zoom(tiles)) => self.player.rig_mut().set_view_width(tiles),
      Some(Command::TakeOff) => self.player.take_off(),
      Some(Command::Land) => self.player.land()?,
      Some(Command::ToggleFirstPerson) => self.player.rig_mut().toggle_first_person(),
      Some(Command::ToggleFreeCamera) => {
        // The free camera starts from where the avatar's was, and going back drops it.
        self.free_camera = match self.free_camera {
          Some(_) => None,
          None => Some(self.player.camera()),
        };
      }
      // What the window keeps, not the player: the text, the weather, the clock, the sound.
      Some(
        command @ (Command::ToggleText
        | Command::NextWeather
        | Command::SkipHours
        | Command::ToggleMute),
      ) => return Ok(Some(command)),
      None => {}
    }

    Ok(None)
  }

  /// Lets go of every key, as when the window loses the keyboard.
  pub(super) fn release_all(&mut self) {
    self.held.release_all();
    self.fly.release_all();
  }

  /// Adds raw mouse motion, for whichever camera is in use: `right` and `down` in the
  /// mouse's own units.
  pub(super) fn mouse_moved(&mut self, right: f64, down: f64) {
    if self.free_camera.is_some() {
      self.fly.mouse_moved(right, down);
    } else {
      self.look.dx += right;
      self.look.dy += down;
    }
  }

  /// Adds scroll, in the pixels a browser counts: positive zooms out.
  pub(super) fn scrolled(&mut self, pixels: f64) {
    self.look.wheel += pixels;
  }

  /// Moves everything on by the time since the last frame, in seconds, in a sea whose tide
  /// now stands `tide_meters` above mean sea level, and gives the view to draw.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`], as [`Player::step`].
  pub(super) fn frame(&mut self, seconds: f64, tide_meters: f64) -> Result<BenchFrame, GameError> {
    // After a stall the next frame would otherwise leap by the whole pause: the frame's
    // length is taken as `frameLength` in main.js takes it, which is 0 for one that is not
    // a number.
    let dt = frame_length(seconds);

    self.player.turn_tide(tide_meters);

    let look = std::mem::take(&mut self.look);

    if let Some(camera) = self.free_camera.as_mut() {
      // The avatar stands where it was left while the free camera flies.
      self
        .player
        .step(dt, &AvatarInput::default(), &Look::default())?;
      self.fly.apply(camera, seconds);

      return Ok(BenchFrame {
        camera: *camera,
        figure: self.player.figure(),
        follows: None,
        water: self.player.water(),
        gate: self.player.gate().clone(),
      });
    }

    let (intent_x, intent_y) = self.held.intent();

    self.player.step(
      dt,
      &AvatarInput {
        intent_x,
        intent_y,
        running: self.held.running(),
        depth: self.held.depth(),
        camera_yaw: 0.0,
      },
      &look,
    )?;

    Ok(BenchFrame {
      camera: self.player.camera(),
      figure: self.player.figure(),
      follows: Some(self.player.followed()),
      water: self.player.water(),
      gate: self.player.gate().clone(),
    })
  }
}
