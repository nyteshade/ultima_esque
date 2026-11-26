//! How willing each creature is to be abroad at a moment, and what the avatar's own
//! breath and dust are told. Mirrors the plain functions of
//! `renderer/outdoor-life-rule.js`.

use world::js_number::min;

/// Country with enough insects over it at night for bats to hunt there. Same values as
/// `BAT_COUNTRY` in outdoor-life-rule.js.
pub const BAT_COUNTRY: [&str; 9] = [
  "grass", "forest", "scrub", "jungle", "savanna", "swamp", "farmland", "road", "hills",
];

/// Rabbits are all out once there is one part in this of full daylight. Same value as
/// `RABBITS_BY`.
const RABBITS_BY: f64 = 3.0;

/// Bats begin to come out as the daylight falls below this, 0–1. Same value as `DUSK`.
const DUSK: f64 = 0.42;

/// Bats are all out once the daylight is one part in this below [`DUSK`]. Same value as
/// `BATS_BY`.
const BATS_BY: f64 = 5.0;

/// How far above the camera's focus, the avatar's chest, the bats hunt, in meters. Same
/// value as `BATS_OVERHEAD`.
pub const BATS_OVERHEAD: f64 = 1.6;

/// How far above the camera's focus the avatar's mouth is, in meters. Same value as
/// `MOUTH_ABOVE_FOCUS`.
pub const MOUTH_ABOVE_FOCUS: f64 = 0.2;

/// How far above its feet a diver's head is, where the bubbles leave, in meters. Same
/// value as `HEAD_ABOVE_FEET`.
pub const HEAD_ABOVE_FEET: f64 = 0.6;

/// The avatar breathes its hardest from this speed up, in tiles per second. Same value
/// as `FULL_EFFORT`.
const FULL_EFFORT: f64 = 3.0;

/// How much of the insects a full wind keeps down. Same value as `WIND_ON_INSECTS`.
const WIND_ON_INSECTS: f64 = 0.6;

/// How far across the ring of a ship's wake grows, in meters. Same value as `WAKE_SIZE`.
pub const WAKE_SIZE: f64 = 9.0;

/// Says how willing rabbits are to be out, 0–1: by day and at dusk, in dry weather.
/// Falling snow (`freezing`) does not keep them in. `day` is how much daylight there is
/// and `fall` how hard rain or snow is falling, each 0–1. Mirrors `rabbitsOut`.
#[must_use]
pub fn rabbits_out(day: f64, fall: f64, freezing: bool) -> f64 {
  min(1.0, day * RABBITS_BY) * (1.0 - if freezing { 0.0 } else { fall })
}

/// Says how much the bats are out: from dusk to dawn in fair weather, over country with
/// insects in it, and not where it is freezing. 1 in the dark, and below nothing by day.
/// `terrain` is the catalog ID of the terrain under the avatar. Mirrors `batsOut`.
#[must_use]
pub fn bats_out(day: f64, fall: f64, terrain: &str, freezing: bool, underwater: bool) -> f64 {
  if freezing || underwater || !BAT_COUNTRY.contains(&terrain) {
    return 0.0;
  }

  min(1.0, (DUSK - day) * BATS_BY) * (1.0 - fall)
}

/// How calm and dry the air is for insects, 0–1, from how hard it is falling and how
/// hard the wind is blowing, each 0–1. Mirrors `insectsCalm`.
#[must_use]
pub fn insects_calm(fall: f64, wind: f64) -> f64 {
  (1.0 - fall) * (1.0 - wind * WIND_ON_INSECTS)
}

/// The country the insects are asked about: the terrain under the avatar, and none
/// (the empty name) under water. Mirrors `insectCountry`.
#[must_use]
pub fn insect_country(terrain: &str, underwater: bool) -> &str {
  if underwater { "" } else { terrain }
}

/// The country the falling leaves are asked about: the terrain under the avatar, and
/// none under water or in the cold. Mirrors `leafCountry`.
#[must_use]
pub fn leaf_country(terrain: &str, underwater: bool, freezing: bool) -> &str {
  if underwater || freezing { "" } else { terrain }
}

/// Says whether the avatar is on its feet, and so leaves footprints. Mirrors `onFoot`.
#[must_use]
pub fn on_foot(flying: bool, swimming: bool) -> bool {
  !flying && !swimming
}

/// Says whether the avatar's breath shows: where the air is `freezing`, while it is on
/// its feet. Mirrors `breathShows`.
#[must_use]
pub fn breath_shows(freezing: bool, flying: bool, swimming: bool) -> bool {
  freezing && on_foot(flying, swimming)
}

/// How hard the avatar is working, for how fast it breathes: up to 1, from its speed in
/// tiles per second. Mirrors `breathEffort`.
#[must_use]
pub fn breath_effort(speed: f64) -> f64 {
  min(1.0, speed / FULL_EFFORT)
}

/// How fast the avatar is running over the ground, for the dust it raises, in meters per
/// second: its speed in tiles per second on tiles of `tile_size_meters`, and nothing off
/// its feet. Mirrors `runnerSpeed`.
#[must_use]
pub fn runner_speed(speed: f64, tile_size_meters: f64, flying: bool, swimming: bool) -> f64 {
  if flying || swimming {
    0.0
  } else {
    speed * tile_size_meters
  }
}

/// How dry the ground is, for the dust a runner raises, 0–1: less as it rains, and not at
/// all where what falls is snow. Mirrors `dustDryness`.
#[must_use]
pub fn dust_dryness(fall: f64, freezing: bool) -> f64 {
  if freezing { 0.0 } else { 1.0 - fall }
}
