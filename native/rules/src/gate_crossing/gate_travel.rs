//! A traveller among the gates, frame by frame: the gate at hand, whether it takes them,
//! the fade across, where they are set down and what the HUD says. Mirrors
//! `createGateTravel` in `renderer/gate-travel.js`.

use world::{Manifest, WorldSampler};

use super::arrival_ground::arrival_ground;
use super::arrival_spot::{Arrival, arrival_spot};
use super::crossing::{GATE_RADIUS, GateApproach, GateCrossing};
use crate::waystone_gates::{
  GateRings, GateSky, NearestGate, gate_notice, gate_state, nearest_gate,
};

/// The world the gates stand in.
#[derive(Debug, Clone, Copy)]
pub struct GateWorld<'a> {
  /// The world manifest.
  pub manifest: &'a Manifest,
  /// World lookups.
  pub sampler: &'a WorldSampler<'a>,
  /// The waystones in their rings, from `gate_rings`.
  pub rings: &'a GateRings,
}

/// What of a traveller the gates go by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateTraveller {
  /// Where they are across the map, in tiles.
  pub x: f64,
  /// Where they are down the map, in tiles.
  pub y: f64,
  /// The way they face, in radians about the vertical.
  pub heading: f64,
  /// True while they fly.
  pub flying: bool,
  /// True while they swim.
  pub swimming: bool,
}

/// What one frame among the gates comes to.
#[derive(Debug, Clone, PartialEq)]
pub struct GateTravelStep {
  /// How far the view is faded to black, 0–1.
  pub dark: f64,
  /// On the one frame the traveller crosses: where to set them down, in tiles, and the
  /// way they then face. Otherwise `None`.
  pub arrival: Option<Arrival>,
  /// What the HUD says of the gate at hand, or an empty string.
  pub notice: String,
  /// The nearest waystone and how far off it is; `None` in a world with none.
  pub near: Option<NearestGate>,
}

/// Follows one traveller among the gates: one of these is made when the world is loaded
/// and [`GateTravel::update`] is called each frame out in the world.
///
/// ```
/// use rules::gate_crossing::{GateTravel, GateTraveller, GateWorld};
/// use rules::waystone_gates::{GATE_MONTH, GateSky, gate_rings};
/// use world::{Manifest, WorldSampler};
///
/// fn frames(manifest: &Manifest, sampler: &WorldSampler<'_>) {
///   // Once, when the world is loaded.
///   let rings = gate_rings(&manifest.landmarks, GATE_MONTH);
///   let gates = GateWorld { manifest, sampler, rings: &rings };
///   let mut travel = GateTravel::new();
///   // Each frame: the frame's length, the avatar, the hour and the day.
///   let (dt, hour, days) = (1.0 / 120.0, 22.0, 3.0);
///   let traveller =
///     GateTraveller { x: 88.0, y: 104.0, heading: 0.0, flying: false, swimming: false };
///   // The last is what says whether something solid stands at a place:
///   // `|x, y| collision.blocked(sampler, x, y)`.
///   let sky = GateSky::at(hour, days);
///   let step = travel.update(&gates, dt, &traveller, &sky, hour, |_x, _y| false);
///
///   if let Some(arrival) = step.arrival {
///     // Set the avatar down at arrival.x, arrival.y, facing arrival.heading.
///     let _ = arrival;
///   }
///
///   // Draw black over the picture at step.dark, and show step.notice on the HUD.
///   let _ = (step.dark, step.notice);
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GateTravel {
  /// The traveller's crossings.
  pub crossing: GateCrossing,
}

impl GateTravel {
  /// A traveller walking the world, clear of every gate.
  pub fn new() -> Self {
    Self::default()
  }

  /// Moves the traveller's dealings with the gates on by a frame of `dt` seconds, as
  /// `frame_length` takes it. `sky` is [`GateSky::at`] the hour and the day, `hour` the
  /// hour of the day, 0–24, and `blocked` says whether something solid stands at a place,
  /// in tiles (`Collision::blocked`).
  ///
  /// Somewhere to stand at the far stone is looked for only once the traveller is at this
  /// one: a gate with nowhere to set a traveller down takes nobody. Where they are set
  /// down goes through `Math.sin` and `Math.cos` in the JavaScript, so it can differ from
  /// it in the last places.
  pub fn update(
    &mut self,
    world: &GateWorld<'_>,
    dt: f64,
    traveller: &GateTraveller,
    sky: &GateSky,
    hour: f64,
    blocked: impl Fn(f64, f64) -> bool,
  ) -> GateTravelStep {
    let GateWorld {
      manifest,
      sampler,
      rings,
    } = *world;
    let standable = |x: f64, y: f64| arrival_ground(manifest, sampler, x, y) && !blocked(x, y);
    let beside = |stone: usize| {
      let stone = rings.stones.get(stone)?;

      arrival_spot(
        manifest.tile_size_meters,
        (stone.x, stone.y),
        traveller.heading,
        standable,
      )
    };
    let near = nearest_gate(manifest, rings, traveller.x, traveller.y);
    let gate = near.map(|near| gate_state(rings, near.stone, sky));
    let meters = near.map_or(f64::INFINITY, |near| near.meters);
    let leads = gate
      .and_then(|gate| gate.destination)
      .filter(|&destination| meters < GATE_RADIUS && beside(destination).is_some());
    let step = self.crossing.update(
      dt,
      &GateApproach {
        stone: near.map(|near| near.stone),
        meters,
        open: gate.map_or(0.0, |gate| gate.open),
        destination: leads,
        afoot: !traveller.flying && !traveller.swimming,
      },
    );

    GateTravelStep {
      dark: step.dark,
      arrival: step.arrive.and_then(beside),
      notice: gate_notice(rings, near, sky, hour),
      near,
    }
  }
}
