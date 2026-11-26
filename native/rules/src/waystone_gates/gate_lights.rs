//! The light the gates at the waystones give: which gates are seen from a place, where
//! each oval of light stands, how bright it is as it wavers and what colour, and the lamp
//! at the nearest one. Mirrors `renderer/gate-light.js`.

use world::Manifest;
use world::js_number::{hypot, sin};
use world::wrap::nearest_wrapped_delta;

use super::gate_rings::GateRings;
use super::gate_state::{GateSky, gate_state};
use crate::color::Rgb;

/// How wide a gate's oval of light is, in meters: a doorway a traveller of 1.8 m walks
/// through upright. Same value as `GATE_WIDTH` in gate-light.js.
pub const GATE_WIDTH: f64 = 1.7;

/// How tall a gate's oval of light is, in meters: twice as tall as it is wide, with room
/// over the head. Same value as `GATE_HEIGHT` in gate-light.js.
pub const GATE_HEIGHT: f64 = 3.4;

/// How high the middle of the oval stands above the stone's foot, in meters: half the
/// oval's height and 0.4 m, so its lowest point clears the ground the stone stands in.
/// Same value as `GATE_LIFT` in gate-light.js.
pub const GATE_LIFT: f64 = 2.1;

/// Gates farther off than this, in meters, are not drawn: 90 tiles of Meridian's 10 m.
/// Same value as `GATE_SEEN_FROM` in gate-light.js.
pub const GATE_SEEN_FROM: f64 = 900.0;

/// How bright the lamp of the nearest gate is fully open, as three.js counts a point
/// light's intensity. Carried from the browser's picture, where it was set by eye and has
/// no derivation: a drawing side with another measure of light matches the browser's
/// picture, not this number. Same value as `LAMP_FULL` in gate-light.js.
pub const LAMP_FULL: f64 = 26.0;

/// How far the lamp reaches, in meters. Carried from the browser's picture, as
/// [`LAMP_FULL`] is. Same value as `LAMP_REACH` in gate-light.js.
pub const LAMP_REACH: f64 = 22.0;

/// How fast the lamp's light falls off with distance, as three.js counts a point light's
/// `decay`. Carried from the browser's picture, as [`LAMP_FULL`] is. Same value as
/// `LAMP_DECAY` in gate-light.js.
pub const LAMP_DECAY: f64 = 1.6;

/// How fast the light of a gate wavers, in radians a second: a slow breath of about five
/// seconds. Same value as `WAVER_RATE` in gate-light.js.
pub const WAVER_RATE: f64 = 1.3;

/// By how much of itself the light of a gate wavers: it never falls below 76% of its
/// full light. Same value as `WAVER` in gate-light.js.
pub const WAVER: f64 = 0.12;

/// One gate as it is drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateLight {
  /// The stone's place in the rings' stones.
  pub stone: usize,
  /// Where the middle of the oval stands, in meters, as `[x, y, z]` with y up: the copy
  /// of the stone nearest the viewer round the map.
  pub position: [f64; 3],
  /// How far the stone is from the viewer over the ground, in meters.
  pub meters: f64,
  /// How bright the gate is at this moment, 0–1: how far open it stands, wavering.
  pub light: f64,
  /// The colour to draw the oval in: the moon's glow times `light`, as linear red, green
  /// and blue.
  pub color: Rgb,
  /// The colour of its light at full, from `gate_glow`.
  pub glow: Rgb,
}

/// The lamp at the nearest gate that is seen, which lights the ground about it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateLamp {
  /// The stone the lamp is at.
  pub stone: usize,
  /// Where it stands, in meters: the middle of that gate.
  pub position: [f64; 3],
  /// Its colour: the gate's glow, as linear red, green and blue.
  pub color: Rgb,
  /// How bright it is: [`LAMP_FULL`] times the gate's light.
  pub intensity: f64,
}

/// Everything there is to draw of the gates in one frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GateLights {
  /// Every gate that is open and within [`GATE_SEEN_FROM`], in the order of the stones.
  pub gates: Vec<GateLight>,
  /// The lamp at the nearest of them (of two as near as each other, the first); `None`
  /// when no gate is seen.
  pub lamp: Option<GateLamp>,
}

/// Says everything there is to draw of the gates this frame. `x` and `y` are where the
/// viewer is, in tiles, which need not be wrapped; `sky` is [`GateSky::at`] the hour and
/// the day; `seconds` is the frame's time, which the light wavers by. A stone whose
/// landmark the manifest does not list is not drawn.
///
/// The waver goes through `Math.sin` in the JavaScript, so a light can differ from it in
/// the last places.
///
/// ```
/// use rules::waystone_gates::{GATE_MONTH, GateSky, gate_lights, gate_rings};
/// use world::Manifest;
///
/// fn draw(manifest: &Manifest, x: f64, y: f64, hour: f64, days: f64, seconds: f64) {
///   // Once, when the world is loaded.
///   let rings = gate_rings(&manifest.landmarks, GATE_MONTH);
///   // Each frame.
///   let lights = gate_lights(manifest, &rings, x, y, &GateSky::at(hour, days), seconds);
///
///   for gate in &lights.gates {
///     // An oval GATE_WIDTH by GATE_HEIGHT at gate.position, coloured gate.color, added
///     // to the picture as light.
///     let _ = (gate.position, gate.color);
///   }
///
///   if let Some(lamp) = lights.lamp {
///     // A point light at lamp.position of lamp.color and lamp.intensity.
///     let _ = (lamp.position, lamp.color, lamp.intensity);
///   }
/// }
/// ```
pub fn gate_lights(
  manifest: &Manifest,
  rings: &GateRings,
  x: f64,
  y: f64,
  sky: &GateSky,
  seconds: f64,
) -> GateLights {
  let ts = manifest.tile_size_meters;
  let mut lights = GateLights::default();
  let mut nearest = f64::INFINITY;

  for (index, stone) in rings.stones.iter().enumerate() {
    let Some(landmark) = manifest.landmarks.get(stone.landmark) else {
      continue;
    };
    let dx = nearest_wrapped_delta(stone.x, x, f64::from(manifest.width_tiles));
    let dy = nearest_wrapped_delta(stone.y, y, f64::from(manifest.height_tiles));
    let meters = hypot(dx, dy) * ts;
    let state = gate_state(rings, index, sky);

    if !(state.open > 0.0 && meters < GATE_SEEN_FROM) {
      continue;
    }

    #[expect(
      clippy::cast_precision_loss,
      reason = "a stone's place in the list is far below 2^53, as it is in the JavaScript"
    )]
    let place = index as f64;
    let light = state.open * (1.0 - WAVER + WAVER * sin(seconds * WAVER_RATE + place));
    let position = [
      (x + dx) * ts,
      landmark.height * ts + GATE_LIFT,
      (y + dy) * ts,
    ];
    let [red, green, blue] = state.glow;

    lights.gates.push(GateLight {
      stone: index,
      position,
      meters,
      light,
      color: [red * light, green * light, blue * light],
      glow: state.glow,
    });

    if meters < nearest {
      nearest = meters;
      lights.lamp = Some(GateLamp {
        stone: index,
        position,
        color: state.glow,
        intensity: LAMP_FULL * light,
      });
    }
  }

  lights
}
