//! What there is to hear out in the world.

use world::WorldSampler;
use world::js_number::{max, min};

use super::cold::{life_in_the_cold, rain_heard};
use crate::audio::sound_scene::SoundScene;
use crate::audio::underfoot::Underfoot;

/// Where to look around the listener for water, in tiles east and south, to decide if
/// the sea is in earshot. Same values as `SHORE_PROBES` in listener.js.
const SHORE_PROBES: [(f64, f64); 8] = [
  (4.0, 0.0),
  (-4.0, 0.0),
  (0.0, 4.0),
  (0.0, -4.0),
  (3.0, 3.0),
  (-3.0, -3.0),
  (3.0, -3.0),
  (-3.0, 3.0),
];

/// How windy the stillest air sounds, 0–1. Same value as the `0.1` in `listenOutdoors`.
const WIND_AT_LEAST: f64 = 0.1;

/// How much windier it sounds in flight, 0–1. Same value as the `0.5` beside `flying`.
const WIND_IN_FLIGHT: f64 = 0.5;

/// How much life ground has that the table of [`lively`] does not list: almost none.
/// Same value as `LIFE_ELSEWHERE`.
const LIFE_ELSEWHERE: f64 = 0.1;

/// The hour at which the dawn chorus peaks: half past six. Same value as the `6.5`.
const CHORUS_PEAK_HOUR: f64 = 6.5;

/// How long before and after its peak the dawn chorus lasts, in hours. Same value as the
/// `1.5`.
const CHORUS_HALF_HOURS: f64 = 1.5;

/// The terrain frogs call from after dark. Same value as the `'swamp'` in
/// `listenOutdoors`.
const FROG_TERRAIN: &str = "swamp";

/// What the listener out in the world is told: where the avatar is and how it moves, what
/// the ground is there, and the weather and hour, which other rules own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutdoorListener<'terrain> {
  /// Where the avatar is, in tiles east.
  pub x: f64,
  /// Where the avatar is, in tiles south.
  pub y: f64,
  /// How fast the avatar is moving, in tiles per second.
  pub speed: f64,
  /// True while the avatar is flying.
  pub flying: bool,
  /// True while the avatar is swimming.
  pub swimming: bool,
  /// Side of one tile, in meters.
  pub tile_size: f64,
  /// Height of mean sea level, in tiles, from the world's manifest. Ground below it is
  /// the sea, whatever the tide is doing: the surf is heard from the same shore at high
  /// water and at low.
  pub sea_level: f64,
  /// ID of the terrain underfoot, as [`crate::whereabouts`] gives it.
  pub terrain: &'terrain str,
  /// True where rain falls as snow, which is silent.
  pub freezing: bool,
  /// True while the listener is under the sea.
  pub underwater: bool,
  /// How hard rain or snow is falling, 0–1.
  pub fall: f64,
  /// How hard the wind blows, 0–1.
  pub wind: f64,
  /// How much daylight there is, 0–1.
  pub day: f64,
  /// The hour of the day, 0–24.
  pub hour: f64,
  /// How loud the nearest campfire is, 0–1; 0 where there is none.
  pub fire: f64,
}

/// What a kind of ground sounds like underfoot, for the grounds that do not sound like
/// grass. Same entries as `UNDERFOOT` in listener.js.
fn underfoot(terrain: &str) -> Option<Underfoot> {
  match terrain {
    "road" | "farmland" | "tundra" => Some(Underfoot::Dirt),
    "desert" => Some(Underfoot::Sand),
    "snow" => Some(Underfoot::Snow),
    "mountains" | "lava" => Some(Underfoot::Stone),
    "bridge" => Some(Underfoot::Wood),
    "swamp" | "river" | "shallows" | "water" | "deep_water" => Some(Underfoot::Water),
    _ => None,
  }
}

/// How much birdsong and insect noise a kind of ground has, 0–1, for the grounds that
/// have more than almost none, and for the open sea, which has none at all: no bird of
/// the land and no cricket is heard from out there. The shallows and a river are not
/// listed, since the land is a few steps off and is heard from them. Same entries as
/// `LIVELY` in listener.js.
fn lively(terrain: &str) -> Option<f64> {
  match terrain {
    "water" | "deep_water" => Some(0.0),
    "forest" | "jungle" => Some(1.0),
    "grass" => Some(0.6),
    "swamp" => Some(0.7),
    "scrub" | "savanna" | "taiga" | "road" | "farmland" => Some(0.5),
    "hills" => Some(0.3),
    _ => None,
  }
}

/// Describes what there is to hear out in the world, for the soundscape. `sampler` is the
/// world's lookups, by which the sea is found.
#[must_use]
pub fn listen_outdoors(sampler: &WorldSampler<'_>, around: &OutdoorListener<'_>) -> SoundScene {
  let surf = SHORE_PROBES
    .iter()
    .any(|&(dx, dy)| sampler.height_at(around.x + dx, around.y + dy) < around.sea_level);
  let in_flight = if around.flying { WIND_IN_FLIGHT } else { 0.0 };
  let life = life_in_the_cold(
    lively(around.terrain).unwrap_or(LIFE_ELSEWHERE),
    around.freezing,
    around.day,
  );

  SoundScene {
    speed: around.speed * around.tile_size,
    on_foot: !around.flying,
    surface: if around.swimming {
      Underfoot::Water
    } else {
      underfoot(around.terrain).unwrap_or(Underfoot::Grass)
    },
    rain: rain_heard(around.fall, around.freezing),
    wind: min(1.0, WIND_AT_LEAST + around.wind + in_flight),
    surf: if surf { 1.0 } else { 0.0 },
    underwater: around.underwater,
    sheltered: false,
    day: around.day,
    life,
    fire: if around.underwater { 0.0 } else { around.fire },
    frogs: around.terrain == FROG_TERRAIN && !around.freezing,
    // The dawn chorus peaks at half past six and is over within an hour and a half.
    chorus: max(
      0.0,
      1.0 - (around.hour - CHORUS_PEAK_HOUR).abs() / CHORUS_HALF_HOURS,
    ),
  }
}
