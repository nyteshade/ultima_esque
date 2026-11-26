//! The four terrains stored at a vertex, added up by their weights. Mirrors the loop at
//! the top of `groundColor` in `renderer/terrain/ground-color.js`.

use world::js_number::element;
use world::{MATERIALS_PER_VERTEX, World};

use super::ground_palette::GroundPalette;
use crate::rules_error::RulesError;

/// The largest stored weight; a vertex's four weights sum to it. Same value as `/ 255`.
const WEIGHT_MAX: f64 = 255.0;

/// Where the share of molten terrain is kept in `surface`, after rock, sand and soil.
/// Same value as `surface[3]`.
const HEAT: usize = 3;

/// What the four terrains stored at a vertex come to.
pub(super) struct Blend {
  /// Their colours, weighted and added.
  pub(super) color: [f64; 3],
  /// Shares of rock, sand and soil, then of molten terrain.
  pub(super) surface: [f64; 4],
  /// Share of road.
  pub(super) trodden: f64,
  /// Share of marsh.
  pub(super) boggy: f64,
  /// Share of field.
  pub(super) tilled: f64,
}

/// Adds up the four terrains stored at a vertex by their weights.
pub(super) fn blend(
  world: &World,
  palette: &GroundPalette,
  vertex: f64,
) -> Result<Blend, RulesError> {
  let per_vertex = f64::from(MATERIALS_PER_VERTEX);
  // The grid holds as many vertices as both of its halves hold in full.
  let missing = || RulesError::NoMaterialThere {
    vertex,
    held: world.material_ids.len().min(world.material_weights.len())
      / MATERIALS_PER_VERTEX as usize,
  };
  let mut sum = Blend {
    color: [0.0; 3],
    surface: [0.0; 4],
    trodden: 0.0,
    boggy: 0.0,
    tilled: 0.0,
  };

  // A vertex between two others has no materials of its own, though a quarter of the way
  // along, the bytes of four vertices line up as if they were one. Same test as
  // `Number.isInteger(vertex)` in ground-color.js; one not a number fails it too.
  if vertex.trunc() != vertex {
    return Err(missing());
  }

  for slot in 0..MATERIALS_PER_VERTEX {
    let position = vertex * per_vertex + f64::from(slot);
    let weight = element(&world.material_weights, position).ok_or_else(missing)?;
    let id = usize::from(element(&world.material_ids, position).ok_or_else(missing)?);
    let (Some([r, g, b]), Some(made)) = (palette.terrain.get(id), palette.surface.get(id)) else {
      return Err(RulesError::TerrainNotListed {
        index: u8::try_from(id).unwrap_or(u8::MAX),
        listed: palette.terrain.len(),
      });
    };
    let weight = f64::from(weight) / WEIGHT_MAX;

    sum.color = [
      sum.color[0] + r * weight,
      sum.color[1] + g * weight,
      sum.color[2] + b * weight,
    ];

    if let Some(slot) = made.slot() {
      sum.surface[slot] += weight;
    }

    if palette.molten == Some(id) {
      sum.surface[HEAT] += weight;
    }

    if palette.road == Some(id) {
      sum.trodden += weight;
    }

    if palette.bog == Some(id) {
      sum.boggy += weight;
    }

    if palette.farm == Some(id) {
      sum.tilled += weight;
    }
  }

  Ok(sum)
}
