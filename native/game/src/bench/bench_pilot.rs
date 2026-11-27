//! What follows a bench's route, whichever kind it is.

use std::sync::Arc;

use rules::day_clock::DayClock;
use world::World;

use super::bench_frame::BenchFrame;
use super::bench_route::BenchRoute;
use super::frame_water::FrameWater;
use super::route_flight::RouteFlight;
use super::route_walk::RouteWalk;
use crate::game_error::GameError;
use crate::gates::GateFrame;
use crate::land::LandSolids;

/// A route being followed, one fixed step per frame.
#[derive(Debug, Clone)]
pub enum BenchPilot {
  /// The free camera flying a route.
  Flight {
    /// The flight's progress.
    flight: RouteFlight,
    /// How far the tide stands above mean sea level throughout, in meters.
    tide_meters: f64,
  },
  /// The avatar walking one. Boxed: it carries the whole of the avatar's state.
  Walk(Box<RouteWalk>),
}

impl BenchPilot {
  /// Starts following `route` over `world`, for a picture of the given `aspect` (width over
  /// height), with the tide `tide_meters` above mean sea level: a bench holds the hour
  /// still, and its tide with it. `solids` is the outlines of what is drawn on the land,
  /// which stop a walk's avatar; `None` is bare ground.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when a walk's world cannot be walked in.
  pub fn new(
    route: BenchRoute,
    world: Arc<World>,
    solids: Option<Arc<LandSolids>>,
    aspect: f64,
    tide_meters: f64,
  ) -> Result<Self, GameError> {
    Ok(match route {
      BenchRoute::Flight(route) => Self::Flight {
        flight: RouteFlight::new(route, world.manifest.tile_size_meters),
        tide_meters,
      },
      BenchRoute::Walk(route) => Self::Walk(Box::new(RouteWalk::new(
        route,
        world,
        solids,
        aspect,
        tide_meters,
      )?)),
    })
  }

  /// Tells a walk's camera the picture's shape. A flight has no use for it.
  pub fn resize(&mut self, aspect: f64) {
    if let Self::Walk(walk) = self {
      walk.resize(aspect);
    }
  }

  /// Tells a walk's avatar the hour and the day, which the gates at the waystones open
  /// by. A flight has no use for it.
  pub fn keep_time(&mut self, clock: DayClock) {
    if let Self::Walk(walk) = self {
      walk.keep_time(clock);
    }
  }

  /// The view for the next frame, moving on by one step, or `None` once the frame at the
  /// route's end has been handed out.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] on a walk, as `Player::step`.
  pub fn next_frame(&mut self) -> Result<Option<BenchFrame>, GameError> {
    match self {
      Self::Flight {
        flight,
        tide_meters,
      } => {
        // The time of the frame about to be handed out, before the flight moves on.
        let water = FrameWater::unmarked(flight.seconds(), *tide_meters);

        Ok(flight.next_camera().map(|camera| BenchFrame {
          camera,
          figure: None,
          follows: None,
          water,
          gate: GateFrame::default(),
        }))
      }
      Self::Walk(walk) => walk.next_frame(),
    }
  }

  /// A few words on what was followed, for the bench's report: the speed and length of a
  /// flight, or how far a walk got.
  #[must_use]
  pub fn summary(&self) -> String {
    match self {
      Self::Flight { flight, .. } => format!(
        "a flight at {:.0} m/s over {:.0} tiles",
        flight.route().speed_meters_per_second,
        flight.route().length_tiles()
      ),
      Self::Walk(walk) => format!(
        "a {} of {:.1} tiles that reached {} of {} waypoints",
        if walk.route().running { "run" } else { "walk" },
        walk.walked_tiles(),
        walk.waypoints_reached(),
        walk.route().waypoints_tiles.len() - 1
      ),
    }
  }
}
