//! The gates a frame draws.

use std::sync::Arc;

use models::Monument;
use render::GateOval;
use rules::day_clock::DayClock;
use rules::waystone_gates::{
  GATE_LIFT, GATE_MONTH, GateLight, GateRings, GateSky, gate_lights, gate_rings,
};
use world::World;

use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::land::{Land, Subject};

/// The gates of one world as a frame sees them, and what was last said of the one at
/// hand. One is made when the world is loaded; [`GateSight::frame`] is the one place the
/// three ways of drawing a frame (the window, a screenshot and a bench) get their gates
/// from, so the same hour and place give the same gates in each.
#[derive(Clone)]
pub struct GateSight {
  /// The world's waystones in their rings.
  rings: GateRings,
  /// The land the waystones stand on, which knows how high each stands and how it is
  /// turned. `None` on bare ground.
  land: Option<Arc<Land>>,
  /// The HUD's line about the gate as it was last logged.
  said: String,
}

impl GateSight {
  /// The gates of `world`, whose waystones stand on `land` (`None` for bare ground).
  #[must_use]
  pub fn new(world: &World, land: Option<Arc<Land>>) -> Self {
    Self {
      rings: gate_rings(&world.manifest.landmarks, GATE_MONTH),
      land,
      said: String::new(),
    }
  }

  /// The world's waystones in their rings.
  #[must_use]
  pub fn rings(&self) -> &GateRings {
    &self.rings
  }

  /// One gate of light as the picture draws it: where `rules::waystone_gates::gate_lights`
  /// puts it over the ground, in the colour it gives, [`GATE_LIFT`] above the foot of the
  /// stone as the land stands it and turned as its ring is. The rule's own height is the
  /// manifest's for the landmark's middle; a waystone the land has fitted to its ground
  /// stands on the highest ground under its plinth, and the gate stands with it. On bare
  /// ground, or if the land stood no waystone there, the rule's height and the landmark's
  /// own turn are kept.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if the landmark could not be laid out.
  pub fn oval(&self, world: &World, light: &GateLight) -> Result<GateOval, GameError> {
    let [east, height, south] = light.position;
    let landmark = self
      .rings
      .stones
      .get(light.stone)
      .map(|stone| stone.landmark);
    let turned = landmark
      .and_then(|index| world.manifest.landmarks.get(index))
      .map_or(0.0, |landmark| landmark.rotation);
    // A waystone the chunk builder's threads have not laid out yet keeps the rule's height
    // until they have.
    let stood = match (&self.land, landmark) {
      (Some(land), Some(index)) => land.site_built(index).and_then(|site| {
        site
          .standings
          .iter()
          .find(|stood| matches!(stood.subject, Subject::Monument(Monument::Waystone)))
          .map(|stood| (stood.y + GATE_LIFT, stood.turn))
      }),
      _ => None,
    };
    let (height, turn) = stood.unwrap_or((height, turned));

    Ok(GateOval {
      position: [east, height, south],
      turn,
      color: light.color,
    })
  }

  /// The gates `view` draws at the hour and day of `clock`: every open gate seen from
  /// where the avatar is, or the free camera when there is none, wavering by the water's
  /// clock. Logs what the HUD says of the gate at hand, once each time it changes to
  /// something; the readout shows it on screen (`GameHud`).
  ///
  /// # Errors
  ///
  /// As [`GateSight::oval`].
  pub fn frame(
    &mut self,
    world: &World,
    clock: &DayClock,
    view: &BenchFrame,
  ) -> Result<Vec<GateOval>, GameError> {
    if view.gate.notice != self.said {
      self.said.clone_from(&view.gate.notice);

      if !self.said.is_empty() {
        println!("{}", self.said);
      }
    }

    let tile = world.manifest.tile_size_meters;
    let (x, y) = view.follows.map_or(
      (
        view.camera.east_meters / tile,
        view.camera.south_meters / tile,
      ),
      |avatar| (avatar.x_tiles, avatar.y_tiles),
    );

    gate_lights(
      &world.manifest,
      &self.rings,
      x,
      y,
      &GateSky::at(clock.hour, clock.days),
      view.water.seconds,
    )
    .gates
    .iter()
    .map(|light| self.oval(world, light))
    .collect()
  }
}
