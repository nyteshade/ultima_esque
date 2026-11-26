//! Everything the picture of one gate needs. Mirrors `gateState` in
//! `renderer/waystone-gates.js`.

use super::gate_destination::gate_destination;
use super::gate_glow::gate_glow;
use super::gate_openness::gate_openness;
use super::gate_rings::GateRings;
use super::lunar_night::lunar_night;
use crate::color::Rgb;
use crate::daylight::Daylight;

/// What of the sky the gates go by, from `daylight`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateSky {
  /// Height of the unit vector toward the sun, -1 to 1.
  pub sun_height: f64,
  /// Height of the unit vector toward the moon, -1 to 1.
  pub moon_height: f64,
  /// Phase of the moon: 0 new, 0.5 full, back to new at 1.
  pub moon_phase: f64,
}

impl GateSky {
  /// What of the sky the gates go by, from the light of the day. Mirrors `gateSky` in
  /// `renderer/waystone-gates.js`.
  #[must_use]
  pub fn of(light: &Daylight) -> Self {
    let [_, sun_height, _] = light.sun;
    let [_, moon_height, _] = light.moon;

    Self {
      sun_height,
      moon_height,
      moon_phase: light.moon_phase,
    }
  }

  /// What of the sky the gates go by at `hour` of the day, 0–24, when `days` whole days
  /// have passed (`DayClock`'s `hour` and `days`). The heights go through `Math.sin` and
  /// `Math.cos` in the JavaScript, so they can differ from it in the last places.
  ///
  /// ```
  /// use rules::waystone_gates::{GATE_MONTH, GateSky, GateState, gate_rings, gate_state};
  /// use world::Manifest;
  ///
  /// /// How far open the gate at a stone stands, where it leads and its colour.
  /// fn gate(manifest: &Manifest, stone: usize, hour: f64, days: f64) -> GateState {
  ///   let rings = gate_rings(&manifest.landmarks, GATE_MONTH);
  ///
  ///   gate_state(&rings, stone, &GateSky::at(hour, days))
  /// }
  /// ```
  #[must_use]
  pub fn at(hour: f64, days: f64) -> Self {
    Self::of(&Daylight::at(hour, days))
  }
}

/// One gate as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateState {
  /// How far open the gate stands, 0–1: always 0 for a stone with no gate tonight.
  pub open: f64,
  /// The place in the rings' stones of the stone it leads to, if it leads anywhere.
  pub destination: Option<usize>,
  /// The colour of its light, as linear red, green and blue.
  pub glow: Rgb,
}

/// Says everything the picture of one gate needs. `stone` is a stone's place in
/// `rings.stones`.
pub fn gate_state(rings: &GateRings, stone: usize, sky: &GateSky) -> GateState {
  let night = lunar_night(sky.moon_phase, rings.ring_size);
  let destination = gate_destination(rings, stone, night);

  GateState {
    open: if destination.is_some() {
      gate_openness(sky.sun_height, sky.moon_height)
    } else {
      0.0
    },
    destination,
    glow: gate_glow(sky.moon_phase),
  }
}
