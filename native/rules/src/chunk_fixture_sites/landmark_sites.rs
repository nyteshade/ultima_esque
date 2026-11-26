//! The landmarks that stand inside one chunk, with what belongs to each. Mirrors
//! `landmarkSites` in `renderer/chunk-fixture-sites.js`.

use world::{Landmark, Manifest, WorldSampler};

use super::chimneys_of::chimneys_of;
use crate::bystanders::miller_of;
use crate::chunk_place::{ChunkPlace, chunk_place, in_chunk, standing_place};
use crate::interiors::climate::{Climate, climate_around};
use crate::mill_site::mill_site;
use crate::rules_error::RulesError;

/// How far a mill's foot is sunk into the ground, in meters, so none floats on a slope.
/// Same value as `MILL_SINK` in chunk-fixture-sites.js.
pub const MILL_SINK: f64 = 0.1;

/// One landmark as it is drawn. Mirrors the `LandmarkSite` typedef in
/// chunk-fixture-sites.js.
#[derive(Debug, Clone, PartialEq)]
pub struct LandmarkSite<'world> {
  /// The landmark, from the manifest.
  pub landmark: &'world Landmark,
  /// Its place in the manifest's list.
  pub index: usize,
  /// The country round it, which decides how it is built.
  pub climate: Climate,
  /// Where it stands, relative to the chunk's corner.
  pub place: ChunkPlace,
  /// How far it is turned about the vertical, in radians.
  pub turn: f64,
  /// Where smoke rises from it, relative to the chunk's corner. Empty for whatever has no
  /// hearth.
  pub chimneys: Vec<ChunkPlace>,
  /// Where its windmill's foot is, if it has one.
  pub mill: Option<ChunkPlace>,
  /// Where its miller stands, if it has one.
  pub miller: Option<ChunkPlace>,
}

/// Lists the landmarks that stand inside the chunk in column `cx` and row `cy`, in the
/// manifest's order, with what belongs to each: the country round it, its chimneys, and a
/// village's mill and miller.
///
/// # Errors
///
/// [`RulesError`] where the country round a landmark cannot be read, as
/// `climate_around` refuses it.
pub fn landmark_sites<'world>(
  manifest: &'world Manifest,
  sampler: &WorldSampler<'_>,
  cx: i32,
  cy: i32,
) -> Result<Vec<LandmarkSite<'world>>, RulesError> {
  manifest
    .landmarks
    .iter()
    .enumerate()
    .filter(|(_, landmark)| in_chunk(manifest, cx, cy, landmark.x, landmark.y))
    .map(|(index, landmark)| {
      let place = chunk_place(manifest, cx, cy, landmark.x, landmark.y, landmark.height);
      let mill = mill_site(manifest, sampler, landmark);
      let post = mill.and_then(|_| miller_of(manifest, sampler, landmark));

      Ok(LandmarkSite {
        landmark,
        index,
        climate: climate_around(manifest, sampler, landmark.x, landmark.y)?,
        place,
        turn: landmark.rotation,
        chimneys: chimneys_of(&landmark.kind, landmark.rotation, place),
        mill: mill.map(|mill| {
          let foot = standing_place(manifest, sampler, cx, cy, mill.x, mill.y);

          ChunkPlace {
            y: foot.y - MILL_SINK,
            ..foot
          }
        }),
        miller: post.map(|post| standing_place(manifest, sampler, cx, cy, post.x, post.y)),
      })
    })
    .collect()
}
