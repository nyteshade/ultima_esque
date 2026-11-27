//! The cloud map: how thick the cloud is at each point of the pattern, how large the
//! pattern lies over the world and how fast the wind carries it. Mirrors
//! `renderer/weather/cloud-pattern.js`.

use world::js_number::{max, min, round};
use world::noise::fbm;

use super::wind::DOWNWIND;
use crate::map_repeat::repeat_fitting;
use crate::textures::{BYTE_MAX, byte_of, whole_byte};

/// Size wanted for one repeat of the cloud pattern, in meters. It is laid over the world at
/// the nearest size that fits the map a whole number of times each way ([`cloud_tiles`]).
/// Same value as `CLOUD_TILE` in cloud-pattern.js.
pub const CLOUD_TILE: f64 = 1900.0;

/// Width and height of the painted cloud map, in texels. Same value as `CLOUD_TEXELS`.
pub const CLOUD_TEXELS: u32 = 512;

/// How far the clouds travel downwind in a second, as a share of one repeat of the
/// pattern: 0.00427 of 1900 m is a little over 8 meters a second. Same value as
/// `CLOUD_DRIFT`.
pub const CLOUD_DRIFT: f64 = 0.004_27;

/// One layer of noise the map is made from: how many times it repeats across the
/// pattern, how many octaves it sums and its seed.
struct Layer {
  /// Lattice cells across the pattern in the first octave.
  cycles: f64,
  /// How many octaves are summed.
  octaves: u32,
  /// Seed of the first octave.
  seed: f64,
}

impl Layer {
  /// The layer's noise at a point of the pattern, about -1 to 1.
  fn at(&self, u: f64, v: f64) -> f64 {
    fbm(u, v, self.cycles, self.octaves, self.seed)
  }
}

/// The large masses of cloud. Same values as `MASS` in cloud-pattern.js.
const MASS: Layer = Layer {
  cycles: 4.0,
  octaves: 4,
  seed: 1201.0,
};

/// What brings the masses' noise from about ±0.62 to 0–1: added, then divided by. Same
/// values as `MASS.lift` and `MASS.range`.
const MASS_LIFT: f64 = 0.62;
/// See [`MASS_LIFT`].
const MASS_RANGE: f64 = 1.24;

/// The billowing of a cloud's edge: a finer noise folded about zero, so its creases are
/// sharp. Same values as `BILLOW`.
const BILLOW: Layer = Layer {
  cycles: 15.0,
  octaves: 4,
  seed: 1213.0,
};

/// How hard the fold of the billow cuts. Same value as `BILLOW.fold`.
const BILLOW_FOLD: f64 = 2.2;

/// The billow that leaves the mass as it is. Same value as `BILLOW.middle`.
const BILLOW_MIDDLE: f64 = 0.55;

/// How much of the billow is added to the mass. Same value as `BILLOW.share`.
const BILLOW_SHARE: f64 = 0.17;

/// The mottling of the cloud's colour. Same values as `MOTTLE`.
const MOTTLE: Layer = Layer {
  cycles: 9.0,
  octaves: 3,
  seed: 1229.0,
};

/// The darkest gray of the mottling, 0–255. Same value as `MOTTLE.dark`.
const MOTTLE_DARK: f64 = 232.0;

/// How far above the darkest the brightest gray is. Same value as `MOTTLE.range`.
const MOTTLE_RANGE: f64 = 23.0;

/// How much bluer than gray the cloud is, in steps of a byte. Same value as `MOTTLE.blue`.
const MOTTLE_BLUE: f64 = 4.0;

/// The middle the mottling's noise swings about. Same value as the `0.5` in `cloudPixel`.
const MOTTLE_MIDDLE: f64 = 0.5;

/// One texel of the cloud map: red, green, blue and thickness, each 0–255, at `u` across
/// and `v` down the pattern, each 0–1. Its thickness is a smooth field with billowing
/// edges, and its colour holds a little mottling. The layer decides how thick the cloud
/// must be to show ([`super::cloud_edge_for`]), so the same map gives a few small clouds
/// on a clear day and a solid sheet under rain.
#[must_use]
pub fn cloud_pixel(u: f64, v: f64) -> [u8; 4] {
  let mass = (MASS.at(u, v) + MASS_LIFT) / MASS_RANGE;
  let billow = 1.0 - BILLOW.at(u, v).abs() * BILLOW_FOLD;
  let thick = min(
    1.0,
    max(0.0, mass + BILLOW_SHARE * (billow - BILLOW_MIDDLE)),
  );
  let shade =
    MOTTLE_DARK + round(MOTTLE_RANGE * min(1.0, max(0.0, MOTTLE_MIDDLE + MOTTLE.at(u, v))));

  [
    whole_byte(shade),
    whole_byte(shade),
    whole_byte(min(BYTE_MAX, shade + MOTTLE_BLUE)),
    byte_of(thick),
  ]
}

/// How large one repeat of the cloud pattern lies over a map `width` meters east and
/// `depth` meters south before it wraps: the size nearest [`CLOUD_TILE`] that fits it a
/// whole number of times each way, in meters east and south, so the cloud over a place is
/// the same however many times the map has been gone round to reach it. Mirrors
/// `cloudTiles`.
#[must_use]
pub fn cloud_tiles(width: f64, depth: f64) -> [f64; 2] {
  [
    repeat_fitting(CLOUD_TILE, width),
    repeat_fitting(CLOUD_TILE, depth),
  ]
}

/// Where in the cloud pattern to look for the cloud over a point on the ground, `x`
/// meters east and `z` meters south, when the clouds' clock stands at `seconds` and one
/// repeat of the pattern lies `tiles` meters east and south ([`cloud_tiles`]): across and
/// down the pattern, in repeats, the pattern repeating at every whole number. Taking the
/// drift away from the lookup carries the pattern itself downwind. Runs on the GPU in both
/// versions; this is the same figures in plain arithmetic.
#[must_use]
pub fn cloud_lookup(x: f64, z: f64, seconds: f64, [east, south]: [f64; 2]) -> [f64; 2] {
  [
    x / east - seconds * (CLOUD_DRIFT * DOWNWIND.x),
    z / south - seconds * (CLOUD_DRIFT * DOWNWIND.z),
  ]
}
