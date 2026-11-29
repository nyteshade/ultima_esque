//! How the inside of a building is lit: the light all round a room, its flames, the day
//! that comes in at its openings, and the street's lamps. Mirrors the lights `buildPlan`
//! in `renderer/interiors/build-plan.js` sets up and three.js's point-light falloff.
//!
//! The figures are written inside that function, which needs a page to run, so no fixture
//! holds this port to it: each names the line it came from. The brightnesses that change
//! with the hour are `place_light`'s and `flicker`'s.

use world::js_number::{max, min};

use crate::color::{Rgb, srgb_to_linear};

/// The light all round inside a room: its colour and its strength. Same values as
/// `new THREE.AmbientLight('#ffe9c8', 0.4)`.
pub const ROOM_AMBIENT: ([u8; 3], f64) = ([0xff, 0xe9, 0xc8], 0.4);

/// The light from above and from below inside a room: the colour a surface facing up
/// gets, the colour one facing down gets, and their strength. Same values as
/// `new THREE.HemisphereLight('#fff1d6', '#3a2f24', 0.45)`.
pub const ROOM_HEMISPHERE: ([u8; 3], [u8; 3], f64) = ([0xff, 0xf1, 0xd6], [0x3a, 0x2f, 0x24], 0.45);

/// The power of the distance every lamp's light falls off by: 2, the inverse square, as
/// light spreading from a small source does. Same value as the decay of every
/// `THREE.PointLight` in build-plan.js.
pub const PHYSICAL_DECAY: f64 = 2.0;

/// How far a flame, a candle or a hearth reaches, in meters, and how its light falls off
/// with distance. Same values as `new THREE.PointLight(item.light.color, item.light.power,
/// 22, 2)`.
pub const FLAME_REACH: f64 = 22.0;
/// See [`FLAME_REACH`].
pub const FLAME_DECAY: f64 = PHYSICAL_DECAY;

/// The colour of the day that comes in at a room's opening, how far it reaches and how it
/// falls off. Same values as `new THREE.PointLight('#fff4dc', 9, 16, 2)`; its brightness
/// is `place_light::door_daylight`.
pub const DAY_IN_COLOR: [u8; 3] = [0xff, 0xf4, 0xdc];
/// See [`DAY_IN_COLOR`].
pub const DAY_IN_REACH: f64 = 16.0;
/// See [`DAY_IN_COLOR`].
pub const DAY_IN_DECAY: f64 = PHYSICAL_DECAY;

/// Where the day's light hangs: this high above the floor, in meters, and this far in from
/// the opening it comes in at. Same values as `daylight.position.set(0, 2.2, halfD - 0.6)`.
pub const DAY_IN_HEIGHT: f64 = 2.2;
/// See [`DAY_IN_HEIGHT`].
pub const DAY_IN_INSIDE: f64 = 0.6;

/// The colour of a street lamp, how far it reaches and how it falls off. Same values as
/// `new THREE.PointLight('#ffc27a', 0, 26, 2)`; its brightness is
/// `place_light::street_lamp`.
pub const STREET_LAMP_COLOR: [u8; 3] = [0xff, 0xc2, 0x7a];
/// See [`STREET_LAMP_COLOR`].
pub const STREET_LAMP_REACH: f64 = 26.0;
/// See [`STREET_LAMP_COLOR`].
pub const STREET_LAMP_DECAY: f64 = PHYSICAL_DECAY;

/// The strength of the light a lit window throws out into the street, as three.js counts a
/// light, when every household is up and it is fully dark: the window's own glow
/// (`place_light::window_glow`) scaled to this.
///
/// A street lamp burns at 22 ([`STREET_LAMP_COLOR`]'s light) and reaches 26 m. A window is
/// a smaller, softer source: at 10 it lays on the paving a meter below and a meter out
/// about 3.2 times the moonlight there, and about 0.45 of what a street lamp lays at the
/// same distance, so the pool under a ground-floor window is plainly a pool and plainly
/// dimmer than a lamp's.
pub const WINDOW_LAMP_POWER: f64 = 10.0;
/// How far a lit window's light reaches into the street, in meters: across a lane and a
/// little onto the far paving, so that the pool under a ground-floor window is a pool and
/// not a wash over the whole square.
pub const WINDOW_LAMP_REACH: f64 = 6.0;
/// How a lit window's light falls off with distance: the inverse square, as every other
/// lamp's does ([`PHYSICAL_DECAY`]).
pub const WINDOW_LAMP_DECAY: f64 = PHYSICAL_DECAY;

/// How far out from the middle of a window's glass its light is hung, in meters: clear of
/// the wall's outside face, so that the light is the street's and not the room's, and near
/// enough that the reveal does not shade the paving below it.
pub const WINDOW_LAMP_OUTSIDE: f64 = 0.4;

/// The least a window's light stands beyond the wall's outside face, in meters. A round
/// tower's glass stands on the chord across the inside face, most of a wall's depth in, so
/// [`WINDOW_LAMP_OUTSIDE`] from the glass alone would leave the light inside the stone.
pub const WINDOW_LAMP_CLEAR: f64 = 0.1;

/// What a window pane looks like seen from inside a room, by day and by night, as sRGB
/// bytes: the bright day beyond it, or the dark. Same colours as `ROOM_PANE` in
/// place-light.js, which `place_light::ROOM_PANE_DAY` and `ROOM_PANE_NIGHT` give as text.
pub const ROOM_PANE_DAY_BYTES: [u8; 3] = [0xdf, 0xea, 0xf5];
/// See [`ROOM_PANE_DAY_BYTES`].
pub const ROOM_PANE_NIGHT_BYTES: [u8; 3] = [0x0d, 0x14, 0x22];

/// The least `distance ^ decay` three.js divides a point light's strength by, so that the
/// light is finite at its own place. Same value as the `0.01` of
/// `getDistanceAttenuation` in three.js's lights shader.
pub const NEAREST_FALLOFF: f64 = 0.01;

/// How much of a point light's strength reaches `distance` meters from it, when it reaches
/// `reach` meters and falls off as the distance to the `decay`: three.js's
/// `getDistanceAttenuation`, the inverse power softened to nothing at the reach.
#[must_use]
pub fn falloff(distance: f64, reach: f64, decay: f64) -> f64 {
  let inverse = 1.0 / max(distance.powf(decay), NEAREST_FALLOFF);
  let share = distance / reach;
  let soft = max(0.0, min(1.0, 1.0 - share * share * share * share));

  inverse * soft * soft
}

/// The light all round inside a room, linear, for a surface whose normal points `up` of
/// its length up (-1 facing down to 1 facing up): the ambient and the hemisphere together,
/// as three.js sums them.
#[must_use]
pub fn room_around(up: f64) -> Rgb {
  let (ambient, ambient_strength) = ROOM_AMBIENT;
  let (sky, ground, hemisphere_strength) = ROOM_HEMISPHERE;
  let share = up * 0.5 + 0.5;
  let [a, s, g] = [ambient, sky, ground].map(srgb_to_linear);

  [0, 1, 2].map(|channel| {
    a[channel] * ambient_strength
      + (g[channel] + (s[channel] - g[channel]) * share) * hemisphere_strength
  })
}

/// The colour of a window pane seen from inside a room, linear, for how much daylight
/// there is, 0–1: as the browser version blends its room panes.
#[must_use]
pub fn room_pane(day: f64) -> Rgb {
  crate::color::lerp(
    srgb_to_linear(ROOM_PANE_NIGHT_BYTES),
    srgb_to_linear(ROOM_PANE_DAY_BYTES),
    day,
  )
}
