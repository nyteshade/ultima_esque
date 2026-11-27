//! The avatar's progress along a walked route.

use std::f64::consts::FRAC_PI_2;

use rules::avatar::{RUN_SPEED, WALK_SPEED};
use std::sync::Arc;

use rules::avatar::AvatarInput;
use rules::day_clock::DayClock;
use rules::{CameraRig, Look};
use world::World;

use super::bench_frame::BenchFrame;
use super::route::leg_length;
use super::route_flight::FIXED_STEP_SECONDS;
use super::walk_route::WalkRoute;
use crate::game_error::GameError;
use crate::land::LandSolids;
use crate::player::Player;

/// How close the avatar must come to a waypoint to have reached it, in tiles: half a tile,
/// so it is on the waypoint's own tile, and well over the longest step a run takes in one
/// frame (3 tiles a second over 120 frames), so it cannot step across without arriving.
pub(crate) const ARRIVAL_TILES: f64 = 0.5;

/// The fastest the walk swings the camera round toward the next waypoint, in radians a
/// second: a quarter turn a second, a brisk but ordinary drag of the mouse. A turn made
/// all at once would be a frame no player ever sees.
const CAMERA_TURN_PER_SECOND: f64 = FRAC_PI_2;

/// A walk along a [`WalkRoute`], one fixed step per frame: the avatar is held to
/// "forward", and the camera is dragged round so that forward is toward the next waypoint.
#[derive(Debug, Clone)]
pub struct RouteWalk {
  /// The route being walked.
  route: WalkRoute,
  /// The avatar and its camera.
  player: Player,
  /// Which waypoint the avatar is making for: a position in the route's list.
  making_for: usize,
  /// How many frames have been handed out.
  frames_walked: u64,
  /// How far the avatar has gone, in tiles.
  walked_tiles: f64,
  /// True once the frame at the walk's end has been handed out.
  finished: bool,
}

impl RouteWalk {
  /// The avatar set down on the route's first waypoint, facing the second, with the camera
  /// behind it at the route's zoom and tilt, for a picture of the given `aspect`, in a sea
  /// whose tide stands `tide_meters` above mean sea level. `solids` is the outlines of
  /// what is drawn on the land, which stop the avatar; `None` is bare ground.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the world cannot be walked in.
  pub fn new(
    route: WalkRoute,
    world: Arc<World>,
    solids: Option<Arc<LandSolids>>,
    aspect: f64,
    tide_meters: f64,
  ) -> Result<Self, GameError> {
    // `WalkRoute::checked` requires two waypoints; a route made by hand without them walks
    // nowhere from the map's corner.
    let [x, y] = route.waypoints_tiles.first().copied().unwrap_or([0.0, 0.0]);
    let [next_x, next_y] = route.waypoints_tiles.get(1).copied().unwrap_or([x, y]);
    let mut player = Player::new(world, solids, x, y, aspect, tide_meters)?;
    let rig = player.rig_mut();

    rig.set_view_width(route.view_width_tiles);
    // The rig's pitch is how high the camera stands, so a view that looks down by some
    // angle has the camera that angle above level.
    rig.turn_to(
      yaw_toward(next_x - x, next_y - y),
      (-route.pitch_degrees).to_radians(),
    );
    // A frame of no length brings the camera to its place without moving the avatar.
    player.step(0.0, &AvatarInput::default(), &Look::default())?;

    Ok(Self {
      route,
      player,
      making_for: 1,
      frames_walked: 0,
      walked_tiles: 0.0,
      finished: false,
    })
  }

  /// The route being walked.
  #[must_use]
  pub fn route(&self) -> &WalkRoute {
    &self.route
  }

  /// The avatar walking it, with its camera.
  #[must_use]
  pub fn player(&self) -> &Player {
    &self.player
  }

  /// How far the avatar has gone so far, in tiles.
  #[must_use]
  pub fn walked_tiles(&self) -> f64 {
    self.walked_tiles
  }

  /// How many of the route's waypoints after the first the avatar has reached.
  #[must_use]
  pub fn waypoints_reached(&self) -> usize {
    self.making_for - 1
  }

  /// Tells the camera the picture's shape: `aspect` is its width over its height.
  pub fn resize(&mut self, aspect: f64) {
    self.player.resize(aspect);
  }

  /// Tells the avatar the hour and the day, which the gates at the waystones open by.
  pub fn keep_time(&mut self, clock: DayClock) {
    self.player.keep_time(clock);
  }

  /// The view for the next frame, moving the walk on by one step, or `None` once the frame
  /// at its end has been handed out. The walk ends when the last waypoint is reached or
  /// the route's time is up.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`], as [`Player::step`].
  pub fn next_frame(&mut self) -> Result<Option<BenchFrame>, GameError> {
    if self.finished {
      return Ok(None);
    }

    let frame = BenchFrame {
      camera: self.player.camera(),
      figure: self.player.figure(),
      follows: Some(self.player.followed()),
      water: self.player.water(),
      gate: self.player.gate().clone(),
    };
    let (x, y) = (self.player.avatar().x, self.player.avatar().y);

    self.frames_walked += 1;

    // Whole frames times a fixed step: exact enough for a limit given in seconds.
    #[expect(
      clippy::cast_precision_loss,
      reason = "a count of frames, far below the 2^53 a double holds exactly"
    )]
    let elapsed = self.frames_walked as f64 * FIXED_STEP_SECONDS;

    while let Some(waypoint) = self.route.waypoints_tiles.get(self.making_for)
      && leg_length([x, y], *waypoint) < ARRIVAL_TILES
    {
      self.making_for += 1;
    }

    let Some([to_x, to_y]) = self.route.waypoints_tiles.get(self.making_for).copied() else {
      self.finished = true;

      return Ok(Some(frame));
    };

    if elapsed >= self.route.most_seconds {
      self.finished = true;

      return Ok(Some(frame));
    }

    // How far the camera has to swing, by the shorter way round, held to what one frame of
    // an ordinary drag turns.
    let off = yaw_toward(to_x - x, to_y - y) - self.player.rig().yaw();
    let most = CAMERA_TURN_PER_SECOND * FIXED_STEP_SECONDS;
    let turn = off.sin().atan2(off.cos()).clamp(-most, most);

    // The avatar keeps going while the camera swings round only if the waypoint lies
    // outside the circle it turns on at full pace (as wide as its pace over the turn's
    // rate); a waypoint inside it would be circled for ever. Else it stands and turns
    // first, as a player does who has gone past where they meant to turn.
    let pace = if self.route.running {
      RUN_SPEED
    } else {
      WALK_SPEED
    };
    let turning_radius = pace / CAMERA_TURN_PER_SECOND;
    let going =
      leg_length([x, y], [to_x, to_y]) >= 2.0 * turning_radius * off.sin().abs() && off.cos() > 0.0;

    self.player.step(
      FIXED_STEP_SECONDS,
      &AvatarInput {
        intent_y: if going { 1.0 } else { 0.0 },
        running: self.route.running,
        ..AvatarInput::default()
      },
      &Look {
        dx: CameraRig::drag_to_orbit(turn),
        ..Look::default()
      },
    )?;
    self.walked_tiles += leg_length([x, y], [self.player.avatar().x, self.player.avatar().y]);

    Ok(Some(frame))
  }
}

/// The camera angle at which "forward" is along a direction given as tiles east and south.
/// Forward is `(-sin(yaw), -cos(yaw))`, as `update` in avatar.js steers it.
fn yaw_toward(east: f64, south: f64) -> f64 {
  (-east).atan2(-south)
}
