//! The walk through a town the town bench follows, laid in the town as it stands.

use std::sync::Arc;

use models::YardItem;
use world::{Facing, World};

use super::walk_grid::{STEP_METERS, WalkGrid};
use crate::game_error::GameError;
use crate::land::{Land, Subject};

/// How far in from the gate the walk begins and ends, in meters: past the gatehouse's
/// passage, in the street.
const INSIDE_GATE_METERS: f64 = 6.0;

/// The share of the town's half width across its front the walk goes out along the cross
/// street at most: short of the lane inside the wall.
const ACROSS_MOST: f64 = 0.8;

/// How near the town's water the walk comes, at most, in meters: the roomiest place this
/// near it, so the walk passes the water and does not squeeze between it and its stalls.
const BY_WATER_METERS: f64 = 6.0;

/// The share of the town's half width across its front that the walk goes out along the
/// cross street from the town's water: well past half of it, short of the lane inside the
/// wall.
const ACROSS_SHARE: f64 = 0.6;

/// The town walk the bench follows: in the first town by name (as find-routes.mjs picks
/// the town of every route that has one), from just inside the gate up to the town's water
/// (its fountain, or the cistern its conduit fills), out along the cross street most of
/// the way to the wall, and back to the gate. Each leg is the shortest way a walker with
/// room to spare finds between the town's things as they stand on their ground, and is
/// cut to the fewest straight stretches that stay clear: waypoints in tiles.
///
/// # Errors
///
/// [`GameError::Argument`] when the world has no town or the town no water or no gate,
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read, and
/// [`GameError::Render`] when the town cannot be laid out.
pub fn town_walk(world: &Arc<World>, land: &Arc<Land>) -> Result<Vec<[f64; 2]>, GameError> {
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let (index, town) = manifest
    .landmarks
    .iter()
    .enumerate()
    .filter(|(_, landmark)| landmark.kind == "town")
    .min_by(|(_, a), (_, b)| a.name.cmp(&b.name))
    .ok_or_else(|| GameError::Argument("a town walk, but the world has no town".to_owned()))?;
  let gate = town
    .gate
    .as_ref()
    .ok_or_else(|| GameError::Argument(format!("a town walk, but {} has no gate", town.name)))?;
  let water = land
    .site(index)?
    .standings
    .iter()
    .find(|stood| {
      matches!(
        stood.subject,
        Subject::Yard(YardItem::Fountain | YardItem::Cistern)
      )
    })
    .map(|stood| (stood.x, stood.z))
    .ok_or_else(|| GameError::Argument(format!("a town walk, but {} has no water", town.name)))?;
  let (half_x, half_y) = town.half_extent_on_map();
  let grid = WalkGrid::new(
    world,
    land,
    (town.x * tile, town.y * tile),
    (half_x * tile, half_y * tile),
  )?;
  let middle = (town.x * tile, town.y * tile);
  let gate_at = (gate.x * tile, gate.y * tile);
  let inward = {
    let (dx, dz) = (middle.0 - gate_at.0, middle.1 - gate_at.1);
    let length = dx.hypot(dz).max(STEP_METERS);

    (dx / length, dz / length)
  };
  let inside_gate = (
    gate_at.0 + inward.0 * INSIDE_GATE_METERS,
    gate_at.1 + inward.1 * INSIDE_GATE_METERS,
  );
  let mut grid = grid;

  // Only the ground the gate opens onto is walked: a garden behind a fence is open ground
  // too, but no way leads into it.
  grid.keep_reached_from(grid.nearest_open(inside_gate)?);

  let start = grid.roomiest_near(inside_gate, INSIDE_GATE_METERS / 2.0)?;
  let by_water = grid.roomiest_near(water, BY_WATER_METERS)?;
  let (across, half_across) = match town.facing {
    Facing::East | Facing::West => ((0.0, 1.0), half_y * tile),
    _ => ((1.0, 0.0), half_x * tile),
  };
  // The cross street runs across the town's front past its market: of the ground the gate
  // opens onto that lies out along it, the roomiest is the street itself, not the lanes
  // and yards between the houses.
  let along = |at: (f64, f64)| (at.0 - water.0) * across.0 + (at.1 - water.1) * across.1;
  let reach = (ACROSS_SHARE * half_across, ACROSS_MOST * half_across);
  let away = grid
    .roomiest_where(|at| (reach.0..=reach.1).contains(&along(at).abs()))
    .ok_or_else(|| GameError::Argument(format!("no cross street in {}", town.name)))?;
  let mut walk = vec![grid.place(start)];

  for (from, to) in [(start, by_water), (by_water, away), (away, start)] {
    let path = grid.path(from, to).ok_or_else(|| {
      GameError::Argument(format!("no way through {} for the town walk", town.name))
    })?;

    walk.extend(
      grid
        .straightened(&path)
        .into_iter()
        .skip(1)
        .map(|at| grid.place(at)),
    );
  }

  Ok(
    walk
      .into_iter()
      .map(|(x, z)| [x / tile, z / tile])
      .collect(),
  )
}
