//! The props of one chunk: the world's records as things the renderer draws.

use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;

use models::{LodChain, Prop, PropSpecies};
use render::{ChunkCoord, ChunkThings, ModelId, PlacedThing, RenderError, narrow};
use rules::models::props::prop_kind;
use rules::prop_instances::{
  LEAF_SHADOW_FROM, SOLID_SHADOW_FROM, is_evergreen, leaf_tint, prop_instance, snow_terrain,
};
use world::{World, WorldSampler};

use super::making::Making;
use super::model_book::ModelBook;

/// What one model of the manifest's list is: its species, and what the rules say of it.
struct Kind {
  /// The species the models crate builds.
  species: PropSpecies,
  /// Whether it has foliage, which takes a cast of leaf colour of its own.
  leafy: bool,
  /// Whether it keeps its needles.
  evergreen: bool,
}

/// Radius of the ball round a model at scale 1, in meters: half the diagonal of the box
/// it fits in. What three.js's `boundingSphere.radius` is to `SOLID_SHADOW_FROM` in the
/// browser version.
fn ball_radius(chain: &LodChain) -> f64 {
  chain.levels[0].bounds().map_or(0.0, |bounds| {
    let [width, height, depth] = bounds.size();

    (width * width + height * height + depth * depth).sqrt() / 2.0
  })
}

/// Every prop of `chunk` as the renderer draws it: where `rules::prop_instances` stands
/// it, in the colours it gives it, as the individual `models::Prop::of_record` says the
/// record is. A prop the world scattered where `built` says something now stands (asked
/// in metres east and south on the map) is left out.
///
/// # Errors
///
/// [`RenderError::World`] when the chunk's records cannot be read, and
/// [`RenderError::Things`] when a record names a model the manifest does not list or no
/// builder knows, naming it.
pub(super) fn chunk_props(
  world: &World,
  book: &ModelBook,
  chunk: ChunkCoord,
  built: &dyn Fn(f64, f64) -> bool,
) -> Result<ChunkThings, RenderError> {
  let manifest = &world.manifest;
  let sampler = WorldSampler::new(world)?;
  let snow = snow_terrain(manifest);
  let kinds: Vec<Option<Kind>> = manifest
    .models
    .iter()
    .map(|id| {
      Some(Kind {
        species: PropSpecies::from_model_id(id)?,
        leafy: prop_kind(id)?.leafy,
        evergreen: is_evergreen(id),
      })
    })
    .collect();
  // A chunk's row and column are far below 2^31.
  let (cx, cy) = (
    i32::try_from(chunk.cx).unwrap_or(i32::MAX),
    i32::try_from(chunk.cy).unwrap_or(i32::MAX),
  );
  let span = f64::from(manifest.chunk_tiles) * manifest.tile_size_meters;
  let corner = (f64::from(chunk.cx) * span, f64::from(chunk.cy) * span);
  let mut models: BTreeMap<ModelId, (Arc<LodChain>, bool)> = BTreeMap::new();
  let mut things = Vec::new();

  for record in world.chunk_props(chunk.cx, chunk.cy)? {
    let kind = kinds
      .get(usize::from(record.model))
      .and_then(Option::as_ref)
      .ok_or_else(|| {
        RenderError::Things(format!(
          "a prop of chunk {},{} names model {} ({:?}), expected one of the {} prop models \
           there are builders for",
          chunk.cx,
          chunk.cy,
          record.model,
          manifest.models.get(usize::from(record.model)),
          PropSpecies::ALL.len()
        ))
      })?;
    let placed = prop_instance(manifest, &sampler, snow, cx, cy, &record, kind.leafy);

    if built(corner.0 + placed.x, corner.1 + placed.z) {
      continue;
    }

    let Some((id, chain)) = book.prop(Prop::of_record(kind.species, &record), Making::Build) else {
      continue;
    };
    let (_, casts) = *models.entry(id).or_insert_with(|| {
      // A model casts a shadow when the ball round it is wide enough to be worth one:
      // the browser version's rule, with the foliage's own line for a model that has it.
      let from = if kind.leafy {
        SOLID_SHADOW_FROM.min(LEAF_SHADOW_FROM)
      } else {
        SOLID_SHADOW_FROM
      };
      let casts = ball_radius(&chain) > from;

      (chain, casts)
    });

    things.push(PlacedThing {
      model: id,
      place: [narrow(placed.x), narrow(placed.y), narrow(placed.z)],
      turn: PlacedThing::turned_about_vertical(placed.turn),
      scale: narrow(placed.scale),
      tint: placed.tint.map(narrow),
      leaf_tint: leaf_tint(&record, kind.evergreen).map(narrow),
      // No two neighbours sway as one: each is as far into the sway as it is turned.
      phase: narrow(record.rotation * TAU),
      casts_shadow: casts,
    });
  }

  Ok(ChunkThings {
    things,
    models: models
      .into_iter()
      .map(|(id, (chain, _))| (id, chain))
      .collect(),
  })
}
