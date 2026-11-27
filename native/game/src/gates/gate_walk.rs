//! One avatar among the gates, a frame at a time.

use rules::avatar::AvatarState;
use rules::day_clock::DayClock;
use rules::gate_crossing::{Arrival, GateTravel, GateTraveller, GateWorld};
use rules::waystone_gates::{GATE_MONTH, GateRings, GateSky, gate_rings};
use world::{Manifest, World, WorldSampler};

use super::gate_frame::GateFrame;

/// The avatar's dealings with the gates at the waystones: whether the one at hand takes it,
/// the fade across and what the HUD says, moved on a frame at a time as `update` in
/// `renderer/waystone-travel.js` moves them. Setting the avatar down where it arrives is
/// left to whoever holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct GateWalk {
  /// The world's waystones in their rings.
  rings: GateRings,
  /// The rule of this traveller's crossings.
  travel: GateTravel,
  /// The hour and the day the gates open by.
  clock: DayClock,
  /// The fade and the HUD's line as the last frame left them.
  frame: GateFrame,
}

impl GateWalk {
  /// An avatar clear of every gate in `world`, at the hour and day of `clock`.
  #[must_use]
  pub fn new(world: &World, clock: DayClock) -> Self {
    Self {
      rings: gate_rings(&world.manifest.landmarks, GATE_MONTH),
      travel: GateTravel::new(),
      clock,
      frame: GateFrame::default(),
    }
  }

  /// Tells the gates the hour and the day, which they open by.
  pub fn keep_time(&mut self, clock: DayClock) {
    self.clock = clock;
  }

  /// The hour and the day the gates open by.
  #[must_use]
  pub fn clock(&self) -> DayClock {
    self.clock
  }

  /// Moves the avatar's dealings with the gates on by a frame of `dt` seconds, for
  /// `avatar` as it stands before it moves this frame in the world of `manifest` and
  /// `sampler`. `blocked` says whether something
  /// solid stands at a place, in tiles. On the one frame the avatar crosses, says where to
  /// set it down and the way it then faces.
  pub fn step(
    &mut self,
    dt: f64,
    manifest: &Manifest,
    sampler: &WorldSampler<'_>,
    avatar: &AvatarState,
    blocked: impl Fn(f64, f64) -> bool,
  ) -> Option<Arrival> {
    let step = self.travel.update(
      &GateWorld {
        manifest,
        sampler,
        rings: &self.rings,
      },
      dt,
      &GateTraveller {
        x: avatar.x,
        y: avatar.y,
        heading: avatar.heading,
        flying: avatar.flying,
        swimming: avatar.swimming,
      },
      &GateSky::at(self.clock.hour, self.clock.days),
      self.clock.hour,
      blocked,
    );

    self.frame = GateFrame {
      dark: step.dark,
      notice: step.notice,
    };

    step.arrival
  }

  /// The fade and the HUD's line as the last frame left them.
  #[must_use]
  pub fn frame(&self) -> &GateFrame {
    &self.frame
  }
}
