//! Who moves the camera.

use rules::day_clock::DayClock;

use super::player_pilot::PlayerPilot;
use crate::bench::{BenchFrame, BenchPilot, BenchRecord};
use crate::game_error::GameError;
use crate::hud::HudFacts;
use crate::land::MoverKey;
use crate::player::Player;
use crate::sound::Hearer;

/// What moves the avatar and the camera from frame to frame in the window.
pub(super) enum Pilot {
  /// The player, with keys and mouse. Boxed: it carries the whole of the avatar's state.
  Player(Box<PlayerPilot>),
  /// A bench route, followed by itself and measured.
  Route {
    /// The route's progress.
    pilot: BenchPilot,
    /// Every frame's times so far. Boxed: it holds a list of times for every part of a
    /// frame.
    record: Box<BenchRecord>,
  },
}

impl Pilot {
  /// The view for the next frame. `seconds` is the time since the frame before, which the
  /// player's movement covers, and `tide_meters` how far the tide of the hour now stands
  /// above mean sea level; a route ignores both, moving one fixed step in the sea of the
  /// hour it was started at, so that every run draws the same frames. `None` once a route
  /// has been followed to its end.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the avatar cannot be moved.
  pub(super) fn frame(
    &mut self,
    seconds: f64,
    tide_meters: f64,
  ) -> Result<Option<BenchFrame>, GameError> {
    match self {
      Self::Player(player) => player.frame(seconds, tide_meters).map(Some),
      Self::Route { pilot, .. } => pilot.next_frame(),
    }
  }

  /// Tells the avatar the hour and the day, which the gates at the waystones open by.
  pub(super) fn keep_time(&mut self, clock: DayClock) {
    match self {
      Self::Player(player) => player.keep_time(clock),
      Self::Route { pilot, .. } => pilot.keep_time(clock),
    }
  }

  /// The player at the controls, if this is a player and not a route.
  pub(super) fn player_mut(&mut self) -> Option<&mut Player> {
    match self {
      Self::Player(player) => Some(player.player_mut()),
      Self::Route { .. } => None,
    }
  }

  /// How far open each door near the player's avatar stands, 0-1 of its swing. A route
  /// opens none.
  pub(super) fn doors_open(&self) -> Vec<(MoverKey, f64)> {
    match self {
      Self::Player(player) => player.doors_open(),
      Self::Route { .. } => Vec::new(),
    }
  }

  /// Who listens to this frame, `view`: the player's avatar, or whoever a route follows,
  /// standing still. `tile` is the side of a tile in meters, and `underwater` whether the
  /// camera is under the sea.
  pub(super) fn hearer(&self, view: &BenchFrame, tile: f64, underwater: bool) -> Hearer {
    match self {
      Self::Player(player) => Hearer::avatar(player.player(), underwater),
      Self::Route { .. } => Hearer::view(view, tile, underwater),
    }
  }

  /// Whether the avatar is in the air, where nobody of the open world is spoken to. A
  /// route's avatar never speaks.
  pub(super) fn flying(&self) -> bool {
    match self {
      Self::Player(player) => player.player().avatar().flying,
      Self::Route { .. } => true,
    }
  }

  /// What the readout is told of whoever this frame, `view`, follows: the player's avatar
  /// (whether or not the free camera is flying), the avatar a route walks, or the camera
  /// a route flies, in a picture whose width over height is `aspect` on a map of
  /// `tile_meters` tiles.
  pub(super) fn hud_facts(&self, view: &BenchFrame, tile_meters: f64, aspect: f64) -> HudFacts {
    match self {
      Self::Player(player) => HudFacts::of_player(player.player()),
      Self::Route { pilot, .. } => match pilot {
        BenchPilot::Walk(walk) => HudFacts::of_player(walk.player()),
        BenchPilot::Flight { flight, .. } => HudFacts::of_camera(
          &view.camera,
          flight.route().speed_meters_per_second,
          tile_meters,
          aspect,
        ),
      },
    }
  }

  /// Tells the avatar's camera the picture's shape: `aspect` is its width over its height.
  pub(super) fn resize(&mut self, aspect: f64) {
    match self {
      Self::Player(player) => player.resize(aspect),
      Self::Route { pilot, .. } => pilot.resize(aspect),
    }
  }
}
