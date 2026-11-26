//! One traveller's crossings. Mirrors `createGateCrossing` in
//! `renderer/gate-crossing.js`.

use world::js_number::{max, min};

use crate::frame_step::frame_length;

/// How near the middle of a waystone the traveller must come to be taken, in meters. A
/// stone is 1.2 m thick at most and the traveller half a meter, so this is a pace from
/// its side. Same value as `GATE_RADIUS` in gate-crossing.js.
pub const GATE_RADIUS: f64 = 2.4;

/// How long the view takes to fade out on stepping in, in seconds. Same value as
/// `FADE_OUT_SECONDS` in gate-crossing.js.
pub const FADE_OUT_SECONDS: f64 = 0.5;

/// How long the view takes to fade back in, in seconds. Same value as `FADE_IN_SECONDS`
/// in gate-crossing.js.
pub const FADE_IN_SECONDS: f64 = 0.7;

/// What a traveller is to the gates in one frame. Mirrors the `GateApproach` typedef in
/// gate-crossing.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateApproach {
  /// The nearest waystone's place among the stones, if there is one.
  pub stone: Option<usize>,
  /// How far off it is, in meters.
  pub meters: f64,
  /// How far open its gate stands, 0–1.
  pub open: f64,
  /// The stone its gate leads to; `None` for none, or for one with nowhere beside it to
  /// stand.
  pub destination: Option<usize>,
  /// True while the traveller walks: nobody is taken from the air or from the water.
  pub afoot: bool,
}

/// What a frame of a crossing gives. Mirrors the `GateStep` typedef in gate-crossing.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateStep {
  /// How far the view has faded, 0 clear to 1 black.
  pub dark: f64,
  /// The stone the traveller is to be set down beside in this frame; `None` in every
  /// frame but the one in which they cross.
  pub arrive: Option<usize>,
}

/// Where a traveller is in a crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossingStage {
  /// Walking the world. `'free'` in gate-crossing.js.
  Free,
  /// Taken by a gate: the view is fading out. `'leaving'` there.
  Leaving,
  /// Set down beside the far stone: the view is fading back in. `'arriving'` there.
  Arriving,
}

impl CrossingStage {
  /// The stage's name as gate-crossing.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Free => "free",
      Self::Leaving => "leaving",
      Self::Arriving => "arriving",
    }
  }
}

/// The rule of one traveller's crossings.
///
/// A gate takes whoever comes within [`GATE_RADIUS`] of its stone on foot while it stands
/// fully open. The view fades out, the traveller is set down beside the far stone, and
/// the view fades in. The gate arrived at cannot take them again until they have stepped
/// out of its radius, so nobody is carried straight back. The fades run by the frames'
/// own time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateCrossing {
  /// Where the traveller is in a crossing.
  pub stage: CrossingStage,
  /// How far the view has faded, 0 clear to 1 black.
  pub dark: f64,
  /// The stone bound for, while leaving.
  pub bound: Option<usize>,
  /// The stone whose gate is held shut to this traveller until they step out of it.
  pub held: Option<usize>,
}

impl Default for GateCrossing {
  fn default() -> Self {
    Self {
      stage: CrossingStage::Free,
      dark: 0.0,
      bound: None,
      held: None,
    }
  }
}

impl GateCrossing {
  /// A traveller walking the world, clear of every gate.
  pub fn new() -> Self {
    Self::default()
  }

  /// Moves the crossing on by a frame of `dt` seconds, as [`frame_length`] takes it: a
  /// frame of no length, or of a length that is not a finite number, moves nothing on.
  pub fn update(&mut self, dt: f64, approach: &GateApproach) -> GateStep {
    let mut arrive = None;
    let step = frame_length(dt);
    let within = approach.stone.is_some() && approach.meters < GATE_RADIUS;

    if self.held.is_some() && !(within && approach.stone == self.held) {
      self.held = None;
    }

    match self.stage {
      CrossingStage::Leaving => {
        self.dark = min(1.0, self.dark + step / FADE_OUT_SECONDS);

        if self.dark >= 1.0 {
          arrive = self.bound;
          self.held = self.bound;
          self.bound = None;
          self.stage = CrossingStage::Arriving;
        }
      }
      CrossingStage::Arriving => {
        self.dark = max(0.0, self.dark - step / FADE_IN_SECONDS);

        if self.dark <= 0.0 {
          self.stage = CrossingStage::Free;
        }
      }
      CrossingStage::Free => {
        if within
          && approach.afoot
          && approach.open >= 1.0
          && approach.destination.is_some()
          && approach.stone != self.held
        {
          self.stage = CrossingStage::Leaving;
          self.bound = approach.destination;
        }
      }
    }

    GateStep {
      dark: self.dark,
      arrive,
    }
  }
}
