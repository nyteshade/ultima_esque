//! What a lit window's light does to the paving below it, reckoned on the CPU with the
//! shader's own falloff: a pool under a ground-floor window, and nothing worth counting ten
//! meters off.

use std::f64::consts::PI;

use rules::atmosphere::{Air, Conditions};
use rules::color::srgb_to_linear;
use rules::daylight::Daylight;
use rules::interiors::place_light::{LAMP_GLOW, WINDOW_GLOW, window_glow};
use rules::interiors::room_light::{
  STREET_LAMP_COLOR, STREET_LAMP_DECAY, STREET_LAMP_REACH, WINDOW_LAMP_DECAY, WINDOW_LAMP_POWER,
  WINDOW_LAMP_REACH,
};
use rules::lamp_light::{LampLight, brightness, lamps_on};
use rules::lighting::Lights;

/// The hour of the picture the pools were missing from.
const NIGHT: f64 = 22.0;

/// The days the clock starts on, which set the moon's phase.
const DAYS: f64 = 3.0;

/// How far below a ground-floor window's glass the paving is, in meters: the sill stands
/// 0.9 m above the floor, the floor 0.15 m above the ground, and the glass's middle half
/// the window's 1.2 m height above the sill.
const PAVING_BELOW: f64 = 0.9 + 0.15 + 0.6;

/// How far out from the wall the paving point under a window is, in meters.
const PAVING_OUT: f64 = 1.0;

/// How far off a window a point is that its light must not reach, in meters.
const FAR_OFF: f64 = 10.0;

/// The least a window's pool may be of the moonlight alone: three times it.
const LEAST_OF_MOONLIGHT: f64 = 3.0;

/// The most a point ten meters off may gain over the moonlight alone: a tenth.
const MOST_FAR_GAIN: f64 = 0.1;

/// The moonlight at [`NIGHT`], as the renderer sends it to the shader: what a matt white
/// surface sends back from the moon, the sky and the ground, and the way to the moon.
struct Moon {
  /// From the moon, on a surface facing it.
  sun: [f64; 3],
  /// From the sky, on a surface that faces up.
  sky: [f64; 3],
  /// From the ground, on a surface that faces down.
  ground: [f64; 3],
  /// Toward the moon, one meter long.
  to_moon: [f64; 3],
}

/// The moonlight at [`NIGHT`] on a clear night, from the rules the renderer itself asks.
fn moon() -> Moon {
  let daylight = Daylight::at(NIGHT, DAYS);
  let air = Air::under(&daylight, &Conditions::CLEAR, 0.0, 0.0);
  let lights = Lights::set(daylight.light_color, air.sun_level, air.sky_level);

  Moon {
    sun: lights
      .sun_color
      .map(|channel| channel * lights.sun_intensity / PI),
    sky: lights
      .sky_color
      .map(|channel| channel * lights.sky_intensity / PI),
    ground: lights
      .ground_color
      .map(|channel| channel * lights.sky_intensity / PI),
    to_moon: daylight.light_direction,
  }
}

/// The brightness of the paving at `position` facing up, lit by the moon and the sky as
/// `lit_and_hazed` in `render/src/scene/glossy.wgsl` lights it, with `lamps` added as
/// `lamps_on` adds them. The paving's own colour is taken as white, so the figures are the
/// light's alone.
fn paving_lit(position: [f64; 3], lamps: &[LampLight], moon: &Moon) -> f64 {
  let normal = [0.0, 1.0, 0.0];
  let up_share = normal[1] * 0.5 + 0.5;
  let around: [f64; 3] = [0, 1, 2]
    .map(|channel| moon.ground[channel] + (moon.sky[channel] - moon.ground[channel]) * up_share);
  let facing_moon = normal[1] * moon.to_moon[1];
  let sun: [f64; 3] = [0, 1, 2].map(|channel| moon.sun[channel] * facing_moon);
  let lit = lamps_on(lamps, position, normal);

  brightness([0, 1, 2].map(|channel| around[channel] + sun[channel] + lit[channel]))
}

/// A lit window's light at [`NIGHT`], hung where the game hangs it: out from the middle of
/// its glass, which is `PAVING_BELOW` above the paving and `WINDOW_LAMP_OUTSIDE` out from
/// the wall.
fn window_lamp() -> LampLight {
  let glow = window_glow(true, 1.0, NIGHT);
  let strength = WINDOW_LAMP_POWER * glow / WINDOW_GLOW;

  LampLight {
    at: [0.0, PAVING_BELOW, 0.0],
    light: srgb_to_linear(hex(LAMP_GLOW)).map(|channel| channel * strength / PI),
    reach: WINDOW_LAMP_REACH,
    decay: WINDOW_LAMP_DECAY,
    // Half a house window's 0.9 m width.
    radius: 0.45,
  }
}

/// A street lamp at [`NIGHT`], for the comparison: the same place as the window's light, so
/// that the two pools are measured at the same distance.
fn street_lamp() -> LampLight {
  let strength = rules::interiors::place_light::street_lamp(0.0, 0.0, 1.0);

  LampLight {
    at: [0.0, PAVING_BELOW, 0.0],
    light: srgb_to_linear(STREET_LAMP_COLOR).map(|channel| channel * strength / PI),
    reach: STREET_LAMP_REACH,
    decay: STREET_LAMP_DECAY,
    radius: 0.03,
  }
}

/// The three sRGB bytes of a colour written `#rrggbb`.
fn hex(color: &str) -> [u8; 3] {
  let byte = |at: usize| u8::from_str_radix(&color[at..at + 2], 16).unwrap_or(0);

  [byte(1), byte(3), byte(5)]
}

/// The paving a meter below and a meter out from a ground-floor window.
fn under_the_window() -> [f64; 3] {
  [PAVING_OUT, 0.0, 0.0]
}

#[test]
fn the_paving_under_a_lit_window_is_at_least_three_times_the_moonlight() {
  let moon = moon();
  let alone = paving_lit(under_the_window(), &[], &moon);
  let lit = paving_lit(under_the_window(), &[window_lamp()], &moon);
  let share = lit / alone;

  println!("pool {share:.3} of the moonlight alone");
  assert!(
    share >= LEAST_OF_MOONLIGHT,
    "the pool under a window is {share:.2} of the moonlight, not {LEAST_OF_MOONLIGHT} times it"
  );
}

#[test]
fn ten_meters_off_a_lit_window_gains_less_than_a_tenth_over_the_moonlight() {
  let moon = moon();
  let alone = paving_lit(under_the_window(), &[], &moon);
  let far = paving_lit([FAR_OFF, 0.0, 0.0], &[window_lamp()], &moon);
  let gain = far / alone - 1.0;

  println!("ten meters off: gain {gain:.4}");
  assert!(
    gain < MOST_FAR_GAIN,
    "ten meters off a window the paving gains {gain:.3} over the moonlight"
  );
}

#[test]
fn a_windows_pool_is_dimmer_than_a_street_lamps_at_the_same_distance() {
  let moon = moon();
  let alone = paving_lit(under_the_window(), &[], &moon);
  let window = paving_lit(under_the_window(), &[window_lamp()], &moon) - alone;
  let street = paving_lit(under_the_window(), &[street_lamp()], &moon) - alone;

  println!(
    "window {window:.4} street {street:.4} share {:.3}",
    window / street
  );
  assert!(
    window < street,
    "a window lays {window:.4} on the paving, a street lamp {street:.4}"
  );
  assert!(window > 0.0 && street > 0.0);
}

#[test]
fn a_window_that_does_not_glow_lays_nothing_on_the_paving() {
  let moon = moon();
  let alone = paving_lit(under_the_window(), &[], &moon);
  // At noon the window's glow is nothing, so no lamp is made for it at all.
  assert_eq!(window_glow(true, 0.0, 12.0), 0.0);
  assert_eq!(paving_lit(under_the_window(), &[], &moon), alone);
}
