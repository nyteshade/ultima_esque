//! The rainbow: when one stands in the sky, how bright, where and how wide its ring is
//! and which colours it has. Mirrors `renderer/weather/rainbow-bow.js`.

use world::js_number::{element, max, min, round, tan};

use crate::frame_step::frame_length;

/// How far away the bow is drawn, in meters. It is a thing of light, so any distance
/// does. Same value as `BOW_REACH` in rainbow-bow.js.
pub const BOW_REACH: f64 = 2600.0;

/// How far out from the point directly opposite the sun the bow's inner edge lies, in
/// degrees: sunlight comes back out of falling rain 42 degrees from where it went in.
/// Same value as `BOW_INNER_DEGREES`.
pub const BOW_INNER_DEGREES: f64 = 40.4;

/// How far out the bow's outer edge lies, in degrees. Same value as `BOW_OUTER_DEGREES`.
pub const BOW_OUTER_DEGREES: f64 = 42.6;

/// The bow's colours from its inner edge to its outer one, as sRGB bytes. Same values as
/// `BOW_BANDS`.
pub const BOW_BANDS: [[u8; 3]; 7] = [
  [0x5a, 0x3f, 0xd0],
  [0x3f, 0x6f, 0xe0],
  [0x3f, 0xc0, 0xd0],
  [0x4f, 0xd0, 0x5a],
  [0xe8, 0xe0, 0x4a],
  [0xf0, 0x90, 0x3a],
  [0xe8, 0x4a, 0x3a],
];

/// The colour at the bow's very edges: black, which fades the bow out, since it is added
/// to the picture and not laid over it. Same value as `BOW_EDGE`.
pub const BOW_EDGE: [u8; 3] = [0x00, 0x00, 0x00];

/// How many rings of faces the bow is drawn with: one between each colour and the next,
/// and one to fade at each edge. Same value as `BOW_RINGS`.
pub const BOW_RINGS: u32 = 8;

/// A bow fainter than this, 0–1, is not drawn. Same value as `BOW_SHOWS_FROM`.
pub const BOW_SHOWS_FROM: f64 = 0.01;

/// How much of its light the brightest bow adds to the picture. Same value as
/// `BOW_OPACITY`.
pub const BOW_OPACITY: f64 = 0.7;

/// How long rain goes on falling yonder after the cloud here has broken, in seconds: the
/// memory of a shower fades from 1 to 0 over this long. Same value as `SHOWER_LINGERS`.
pub const SHOWER_LINGERS: f64 = 70.0;

/// A shower, 0–1, is this much brighter as a bow, up to a full one. Same value as
/// `SHOWER_GAIN`.
const SHOWER_GAIN: f64 = 1.4;

/// Sunlight, as a share of a clear day, must be above this for a bow. Same value as
/// `SUN_FROM`.
const SUN_FROM: f64 = 0.45;

/// What sunlight there is above [`SUN_FROM`] is scaled by this. Same value as `SUN_GAIN`.
const SUN_GAIN: f64 = 1.8;

/// The sun must stand lower than this, as the upward part of the unit vector toward it
/// (about 38 degrees up), or the whole ring is under the land. Same value as `SUN_BELOW`.
pub const SUN_BELOW: f64 = 0.62;

/// Degrees in half a turn. Same value as the `180` in `ringRadius`.
const HALF_TURN_DEGREES: f64 = 180.0;

/// How far from the middle of the ring an angle of `degrees` out from the point opposite
/// the sun is, in meters, at [`BOW_REACH`]. Goes through `Math.tan`.
fn ring_radius(degrees: f64) -> f64 {
  BOW_REACH * tan(degrees * std::f64::consts::PI / HALF_TURN_DEGREES)
}

/// Radius of the bow's inner and outer edges where it is drawn, in meters. Same values
/// as `BOW_INNER` and `BOW_OUTER`.
#[must_use]
pub fn bow_edges() -> [f64; 2] {
  [
    ring_radius(BOW_INNER_DEGREES),
    ring_radius(BOW_OUTER_DEGREES),
  ]
}

/// How much rain is in the air somewhere in view, 0–1: what is falling here now, or the
/// fading memory of the last shower. `showers` is the answer of the frame before (0 to
/// begin with), `fall` how hard rain is coming down here, 0–1, and `dt` the frame's
/// length in seconds, as [`frame_length`] takes it.
#[must_use]
pub fn showers_after(showers: f64, fall: f64, dt: f64) -> f64 {
  max(fall, showers - frame_length(dt) / SHOWER_LINGERS)
}

/// How bright the rainbow is, 0 for none to 1 for the brightest. It needs rain in the air
/// and the sun out at once, which mostly happens as a shower is passing. `showers` is how
/// much rain is in the air ([`showers_after`]), `sun` the sunlight under the weather as a
/// share of a clear day, `day` how much it is day, 0–1, `sun_height` the upward part of
/// the unit vector toward the sun, and `unseen` true under a roof, under ground, or where
/// it is freezing.
#[must_use]
pub fn bow_strength(showers: f64, sun: f64, day: f64, sun_height: f64, unseen: bool) -> f64 {
  if unseen {
    return 0.0;
  }

  min(1.0, showers * SHOWER_GAIN)
    * max(0.0, sun - SUN_FROM)
    * SUN_GAIN
    * day
    * if sun_height < SUN_BELOW { 1.0 } else { 0.0 }
}

/// The colour of the bow at a point between its edges, `across` being 0 at the inner edge
/// to 1 at the outer: one of [`BOW_BANDS`], or [`BOW_EDGE`] at either edge and for a
/// place that is not a number.
#[must_use]
pub fn bow_color(across: f64) -> [u8; 3] {
  let band = round(across * f64::from(BOW_RINGS)) - 1.0;

  element(&BOW_BANDS, band).unwrap_or(BOW_EDGE)
}

/// Where the middle of the bow's ring stands, in meters: opposite the sun, [`BOW_REACH`]
/// from the eye. The ring faces the eye. `eye` is in meters east, up and south, and `sun`
/// the unit vector toward the sun, the same way.
#[must_use]
pub fn bow_middle(eye: [f64; 3], sun: [f64; 3]) -> [f64; 3] {
  let [x, y, z] = eye;
  let [sun_x, sun_y, sun_z] = sun;

  [
    x + sun_x * -BOW_REACH,
    y + sun_y * -BOW_REACH,
    z + sun_z * -BOW_REACH,
  ]
}

/// How the bow shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BowGlow {
  /// Whether it is drawn.
  pub visible: bool,
  /// How much of its light it adds to the picture.
  pub opacity: f64,
}

/// How the bow shows when it is `strength` bright ([`bow_strength`]).
#[must_use]
pub fn bow_glow(strength: f64) -> BowGlow {
  BowGlow {
    visible: strength > BOW_SHOWS_FROM,
    opacity: strength * BOW_OPACITY,
  }
}
