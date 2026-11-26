//! Where a village's scarecrow stands. Mirrors `scarecrowOf` in bystanders.js.

use super::fields::{HANDS, fields_of, ranked};
use world::{Landmark, Manifest, WorldSampler};

/// The scarecrow's field is this many places past the last farmhand's in the ranking,
/// so one field lies between them. Same value as the `+ 1` in `scarecrowOf`.
const PAST_THE_HANDS: usize = 1;

/// From a tile's corner to its middle, in tiles. Same value as the `0.5`s in
/// `scarecrowOf`.
const TILE_MIDDLE: f64 = 0.5;

/// The tile's number picks one of this many facings. Same value as the `% 628` in
/// `scarecrowOf`: a full turn in hundredths of a radian, to the whole number below.
const FACINGS: u32 = 628;

/// A facing is this many to the radian. Same value as the `/ 100` in `scarecrowOf`.
const FACINGS_PER_RADIAN: f64 = 100.0;

/// Where a scarecrow stands and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scarecrow {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// The way it faces, in radians about the vertical, from 0 up to 6.27.
  pub turn: f64,
}

/// Finds where a village's scarecrow stands: in the middle of one of its fields, a
/// different one from those its people are working in. `None` if the village has too
/// few fields for one.
pub fn scarecrow_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Scarecrow> {
  let plots = ranked(fields_of(manifest, sampler, landmark));
  let plot = plots.get(HANDS + PAST_THE_HANDS)?;

  Some(Scarecrow {
    x: plot.tx + TILE_MIDDLE,
    y: plot.ty + TILE_MIDDLE,
    turn: f64::from(plot.key % FACINGS) / FACINGS_PER_RADIAN,
  })
}
