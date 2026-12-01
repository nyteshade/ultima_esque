//! Run the window program to its end.

use rules::tide_height::tide_at;
use std::path::Path;
use std::sync::Arc;

use winit::event_loop::{ControlFlow, EventLoop};
use world::{World, WorldSampler};

use super::app::App;
use super::pilot::Pilot;
use super::player_pilot::PlayerPilot;
use crate::bench::{BenchPilot, BenchRoute};
use crate::game_error::GameError;
use crate::land::{LandSolids, at_landmark, shared_land};
use crate::life::LifeRun;
use crate::options::{Options, ViewKind};
use crate::player::start_player;
use crate::sound::GameSound;
use crate::starting_camera::starting_camera;

/// The picture's shape before the window has one: square. The window tells the camera its
/// real shape as soon as it opens.
const UNKNOWN_ASPECT: f64 = 1.0;

/// Opens the window and runs until it is closed, Escape ends it (the second press for a
/// player, whose first lets the mouse go; the first for a route), `--frames` frames have
/// been shown or, with a `route`, the route has been followed. Without a route the player
/// walks the world; with one the route is followed and its frame times are printed at the
/// end.
///
/// On macOS this must be called on the main thread.
///
/// # Errors
///
/// Any [`GameError`]: the world, the route, the window, the GPU or the drawing failed.
pub fn run_window(options: &Options, route: Option<&Path>) -> Result<(), GameError> {
  let world = Arc::new(World::load(&options.world)?);
  // `--landmark NAME` sets the avatar down before the landmark, facing it, as it does for
  // a screenshot: the way to walk straight up to a cave or a ruin and go down.
  let located = at_landmark(options, &world)?;
  let options = &located;
  // One land for the picture and for the avatar: what is drawn is what stops it.
  let land = shared_land(&world, options);
  // The window's frame never waits for a chunk's outlines: they are worked out aside.
  let solids = land
    .as_ref()
    .map(|land| Arc::new(LandSolids::of_land(&world, land).built_aside()));
  // The world as life reads it, kept here for as long as the window runs.
  let lived = Arc::clone(&world);
  let sampler = WorldSampler::new(&lived)?;
  let life = LifeRun::new(&lived, &sampler, land.clone(), solids.clone());
  let pilot = match route {
    Some(path) => Pilot::Route {
      // A route's hour stands still, and its tide with it.
      pilot: BenchPilot::new(
        BenchRoute::load(path)?,
        Arc::clone(&world),
        solids.clone(),
        UNKNOWN_ASPECT,
        tide_at(options.hour),
      )?,
      record: Box::default(),
    },
    None => {
      let free_camera = match options.view {
        Some(ViewKind::Fly) => Some(starting_camera(options, &world)?),
        Some(ViewKind::Third | ViewKind::First) | None => None,
      };

      Pilot::Player(Box::new(PlayerPilot::new(
        start_player(options, &world, solids.clone(), UNKNOWN_ASPECT)?,
        free_camera,
      )))
    }
  };

  let event_loop = EventLoop::new().map_err(GameError::EventLoop)?;
  // Run the loop continuously instead of sleeping until the next OS event.
  event_loop.set_control_flow(ControlFlow::Poll);

  // Opened before the window, so that what it says comes first in the log.
  let sound = GameSound::start(options, route.is_some());
  let mut app = App::new(options.clone(), world, land, pilot, sound, life);

  event_loop.run_app(&mut app).map_err(GameError::EventLoop)?;

  // winit's callbacks return nothing, so a failure inside one is carried out through `app`.
  app.into_result()
}
