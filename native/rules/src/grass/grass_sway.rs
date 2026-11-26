//! The figures by which grass fades in round the avatar, sways in the wind and is trodden
//! down, and each step of that as a plain function. Mirrors
//! `renderer/grass/grass-sway.js`.
//!
//! The grass shader does these steps for every corner of every blade: they run on the GPU
//! in both versions, figures only. The native shader takes the figures from here (rule 17
//! of the guidelines); the functions say in plain numbers what it works out, and a fixture
//! holds them to the JavaScript ones.

use world::js_number::{hypot, sin};
use world::noise::smoothstep;

use super::blade_clump::BLADE_HEIGHT;

/// Grass stands whole out to this share of the radius it is drawn to, and has shrunk to
/// nothing at the radius, so it fades in instead of popping. Same value as `FADE_FROM` in
/// grass-sway.js.
pub const FADE_FROM: f64 = 0.55;

/// The quick wave of the wind's gusts: how fast its phase runs, in radians a second, and
/// how fast it changes with meters east and meters south, in radians a meter. Same values
/// as `QUICK_GUST.rate`, `.east` and `.south`.
pub const QUICK_GUST: [f64; 3] = [1.7, 0.31, 0.23];

/// The slow wave of the wind's gusts, whose crests run north to south: how fast its phase
/// runs, in radians a second, and how fast it changes with meters east, in radians a
/// meter. Same values as `SLOW_GUST.rate` and `.east`.
pub const SLOW_GUST: [f64; 2] = [0.6, 0.07];

/// The slow wave counts for this share of the quick one. Same value as `SLOW_GUST_SHARE`.
pub const SLOW_GUST_SHARE: f64 = 0.6;

/// How far a gust of 1 moves the tip of a blade of full height, in meters east and south,
/// before the wind's strength is counted. Same values as `GUST_REACH.east` and `.south`.
pub const GUST_REACH: [f64; 2] = [0.09, 0.05];

/// The gusts are multiplied by the wind's strength, 0–1, times this, plus
/// [`GUST_IN_STILL_AIR`]. Same value as `GUST_PER_WIND`.
pub const GUST_PER_WIND: f64 = 2.6;

/// How much of the gusts moves the grass when the air is still. Same value as
/// `GUST_IN_STILL_AIR`.
pub const GUST_IN_STILL_AIR: f64 = 0.35;

/// How far a steady wind of full strength leans the tip of a blade of full height
/// downwind, in meters east and south. Same values as `WIND_LEAN.east` and `.south`.
pub const WIND_LEAN: [f64; 2] = [0.22, 0.08];

/// Grass is trodden flat within the first of these distances of where the avatar stands,
/// and stands untouched from the second, in meters. Same values as `TREAD_EDGE`.
pub const TREAD_EDGE: [f64; 2] = [0.2, 0.7];

/// How far the tip of a trodden blade of full height is pushed away from the avatar's
/// legs, in meters. Same value as `TREAD_PUSH`.
pub const TREAD_PUSH: f64 = 0.22;

/// How far the tip of a trodden blade of full height is pressed down, in meters. Same
/// value as `TREAD_PRESS`.
pub const TREAD_PRESS: f64 = 0.1;

/// How much of itself a clump shows when its root is `distance` meters from the focus and
/// grass is drawn out to `radius` meters: 1 for a whole clump, down to 0 at the radius and
/// beyond. Mirrors `grassFade`.
#[must_use]
pub fn grass_fade(radius: f64, distance: f64) -> f64 {
  1.0 - smoothstep(radius * FADE_FROM, radius, distance)
}

/// How much a corner of a blade moves with the wind and the tread, against the tip of a
/// blade of full height: 0 at the root, most at the tip. `height` is how high the corner
/// is in the clump before scaling, in meters; `scale` how large the clump is drawn; `fade`
/// how much of itself it shows, 0–1. Mirrors `bladeBend`.
#[must_use]
pub fn blade_bend(height: f64, scale: f64, fade: f64) -> f64 {
  let share = height / BLADE_HEIGHT;

  share * share * scale * fade
}

/// The wind's gust, between -1.6 and 1.6, at `seconds` for a clump rooted `x` meters east
/// and `z` meters south. Mirrors `grassGust`. It goes through `Math.sin`, so an answer can
/// differ from JavaScript's in the last place.
#[must_use]
pub fn grass_gust(seconds: f64, x: f64, z: f64) -> f64 {
  let [quick_rate, quick_east, quick_south] = QUICK_GUST;
  let [slow_rate, slow_east] = SLOW_GUST;

  sin(seconds * quick_rate + x * quick_east + z * quick_south)
    + sin(seconds * slow_rate + x * slow_east) * SLOW_GUST_SHARE
}

/// How far the wind moves a corner of a blade, in meters east and south, for the gust
/// there ([`grass_gust`]), how much the corner moves ([`blade_bend`]) and how hard the
/// wind is blowing, 0–1. Mirrors `grassSway`.
#[must_use]
pub fn grass_sway(gust: f64, bend: f64, wind: f64) -> [f64; 2] {
  let gusting = wind * GUST_PER_WIND + GUST_IN_STILL_AIR;
  let [reach_east, reach_south] = GUST_REACH;
  let [lean_east, lean_south] = WIND_LEAN;

  [
    gust * reach_east * bend * gusting + wind * lean_east * bend,
    gust * reach_south * bend * gusting + wind * lean_south * bend,
  ]
}

/// How trodden a corner of a blade is, 0 for untouched grass: `distance` is how far the
/// clump's root is from where the avatar stands, in meters, `bend` how much the corner
/// moves ([`blade_bend`]), and `trodden` 1 when the avatar is standing there and 0 when it
/// is not. Mirrors `grassTread`.
#[must_use]
pub fn grass_tread(distance: f64, bend: f64, trodden: f64) -> f64 {
  let [flat_within, untouched_from] = TREAD_EDGE;

  (1.0 - smoothstep(flat_within, untouched_from, distance)) * bend * trodden
}

/// How far the tread moves a corner of a blade, in meters east, up and south: away from
/// the avatar's legs, and down. `off` is the clump's root from where the avatar stands, in
/// meters east and south, and `tread` how trodden the corner is ([`grass_tread`]). A clump
/// rooted exactly where the avatar stands has no side to be pushed to and is only pressed
/// down. Mirrors `grassPush`.
#[must_use]
pub fn grass_push([off_x, off_z]: [f64; 2], tread: f64) -> [f64; 3] {
  let far = hypot(off_x, off_z);
  let press = tread * -TREAD_PRESS;

  if far == 0.0 {
    return [0.0, press, 0.0];
  }

  [
    off_x / far * tread * TREAD_PUSH,
    press,
    off_z / far * tread * TREAD_PUSH,
  ]
}
