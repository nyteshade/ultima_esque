//! The herd of one square of the map, as it first stands.

use std::f64::consts::PI;

use world::js_number::{cos, sin, to_int32};
use world::rng::{Mulberry32, hash_ints};
use world::wrap::wrap_index;
use world::{Manifest, WorldSampler};

use super::animal::{Animal, BLOCKED_FROM, HALF_TURNS, ROAM};
use super::grazer_kind::grazer_kind;
use super::herd_squares::herd_squares;
use crate::rules_error::RulesError;
use crate::terrain_id_at::terrain_id_at;

/// Mixed into the seed of every square's herd, so herds differ from other seeded things.
/// Same value as `SEED_SALT`.
const SEED_SALT: i32 = 4242;

/// A herd's home is at least this far into its square, as a share of its side. Same
/// value as `HOME_INSET`.
const HOME_INSET: f64 = 0.25;

/// How much further into its square a herd's home may be, as a share of its side. Same
/// value as `HOME_RANGE`.
const HOME_RANGE: f64 = 0.5;

/// The chance that a square of the right ground has no herd all the same. Same value as
/// `EMPTY`.
const EMPTY: f64 = 0.35;

/// The fewest animals in a herd. Same value as `FEWEST`.
const FEWEST: f64 = 4.0;

/// How many more animals there may be, less one. Same value as `MORE`.
const MORE: f64 = 6.0;

/// The smallest animal, as a share of its kind's size. Same value as `SMALLEST`.
const SMALLEST: f64 = 0.8;

/// How much larger the largest is, as a share of its kind's size. Same value as
/// `SIZE_RANGE`.
const SIZE_RANGE: f64 = 0.35;

/// A herd starts scattered within this share of its roaming. Same value as `SCATTER`.
const SCATTER: f64 = 0.6;

/// An animal starts with up to this long to rest, in seconds. Same value as
/// `FIRST_REST`.
const FIRST_REST: f64 = 12.0;

/// An animal starts up to this far into its stride, in radians. Same value as
/// `FIRST_STRIDE`.
const FIRST_STRIDE: f64 = 6.0;

/// A herd: `Herd` in herd-range.js.
#[derive(Debug, Clone, PartialEq)]
pub struct Herd {
  /// Catalog ID of the terrain the herd lives on: its key in `GRAZERS`, by which
  /// `grazer_kind` gives the animals' look.
  pub ground: &'static str,
  /// Its animals.
  pub animals: Vec<Animal>,
}

/// Says what herd lives in a square of the map, if any, as it first stands. A herd is
/// always found in the same place: it is drawn from the square's own number, the same a
/// whole map away. `sx` and `sy` are the square's column and row, not wrapped. Mirrors
/// `settleHerd`.
///
/// # Errors
///
/// [`RulesError::NoTerrainThere`] when the square is not a finite number, so it has no
/// ground, and [`RulesError::TerrainNotListed`] when the grid names a terrain the
/// manifest lacks. The JavaScript throws a `RangeError` with the same words.
pub fn settle_herd(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  sx: f64,
  sy: f64,
) -> Result<Option<Herd>, RulesError> {
  let tile = manifest.tile_size_meters;
  let squares = herd_squares(manifest);
  let mut rng = Mulberry32::new(hash_ints(&[
    to_int32(wrap_index(sx, squares.across)),
    to_int32(wrap_index(sy, squares.down)),
    SEED_SALT,
  ]));
  let home_x = (sx + HOME_INSET + rng.next_f64() * HOME_RANGE) * squares.width;
  let home_y = (sy + HOME_INSET + rng.next_f64() * HOME_RANGE) * squares.height;
  let Some((ground, kind)) = grazer_kind(terrain_id_at(manifest, sampler, home_x, home_y)?) else {
    return Ok(None);
  };

  if rng.next_f64() < EMPTY || sampler.blocked_at(home_x, home_y) >= BLOCKED_FROM {
    return Ok(None);
  }

  let count = FEWEST + (rng.next_f64() * MORE).floor();
  let mut animals = Vec::new();
  let mut made = 0.0;

  while made < count {
    let size = kind.size * (SMALLEST + rng.next_f64() * SIZE_RANGE);
    let turn = rng.next_f64() * PI * HALF_TURNS;
    let reach = rng.next_f64() * ROAM * SCATTER;
    let rest = rng.next_f64() * FIRST_REST;
    let stride = rng.next_f64() * FIRST_STRIDE;

    animals.push(Animal {
      size,
      x: home_x * tile + cos(turn) * reach,
      z: home_y * tile + sin(turn) * reach,
      goal_x: home_x * tile,
      goal_z: home_y * tile,
      rest,
      stride,
      home_x: home_x * tile,
      home_z: home_y * tile,
      alarm: 0.0,
      down: 0.0,
      heading: 0.0,
      neck: 0.0,
      walking: false,
      y: 0.0,
    });
    made += 1.0;
  }

  Ok(Some(Herd { ground, animals }))
}
