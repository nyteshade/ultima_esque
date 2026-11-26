//! The solid outlines of one chunk, sorted so that a walker asks only those near it.

use std::collections::BTreeMap;

use models::{Collider, ColliderShape};
use render::{ChunkCoord, ChunkThings, ModelId, RenderError};

use super::solid_hit::SolidHit;
use super::solid_outline::SolidOutline;
use super::solid_walker::Walker;

/// Side of one cell of a chunk's index, in meters. Several times the widest prop (a
/// boulder two meters through at the largest scale a record holds), so nearly every
/// outline lies in one cell and a walker asks one cell or two; and less than a tile, so a
/// cell of thick forest, where trunks stand some three meters apart, holds a handful.
const CELL_METERS: f64 = 8.0;

/// Every solid outline of the things one chunk draws: each model's own level-0
/// colliders, set down where each thing stands, and the ground built there.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidChunk {
  /// Every outline, thing by thing in the chunk's own order.
  outlines: Vec<SolidOutline>,
  /// Side of the chunk, in meters.
  side: f64,
  /// Cells along one side of the chunk.
  across: usize,
  /// For each cell, row by row, which outlines' boxes reach into it (or lie beyond the
  /// chunk's edge nearest it): positions in `outlines`.
  cells: Vec<Vec<u32>>,
  /// The outlines whose boxes reach past the chunk's edge, which a walker in the next
  /// chunk can run into: positions in `outlines`.
  overhanging: Vec<u32>,
}

/// How many `whole` is as a count of cells, zero or more.
fn cell_count(whole: f64) -> usize {
  // A chunk is a few hundred meters, so a few dozen cells; anything else saturates.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of cells along a chunk, floored at zero; saturating is right beyond it"
  )]
  let count = whole.max(0.0) as usize;

  count
}

impl SolidChunk {
  /// The outlines of everything `things` says stands in `chunk`, whose side is `side`
  /// meters, and of the ground `built` there (in meters from the chunk's corner).
  ///
  /// # Errors
  ///
  /// [`RenderError::Things`] when a thing names a model its chunk did not hand over,
  /// naming it: `ChunkThings::models` must hold every model `things` names.
  pub fn of(
    things: &ChunkThings,
    built: &[Collider],
    chunk: ChunkCoord,
    side: f64,
  ) -> Result<Self, RenderError> {
    let colliders: BTreeMap<ModelId, &[Collider]> = things
      .models
      .iter()
      .map(|(id, chain)| (*id, chain.levels[0].colliders.as_slice()))
      .collect();
    let mut outlines = Vec::new();

    for (index, thing) in things.things.iter().enumerate() {
      let own = colliders.get(&thing.model).ok_or_else(|| {
        RenderError::Things(format!(
          "thing {index} of chunk {},{} is drawn from model {}, expected one of the {} \
           models the chunk handed over",
          chunk.cx,
          chunk.cy,
          thing.model.0,
          things.models.len()
        ))
      })?;
      let index = u32::try_from(index).unwrap_or(u32::MAX);

      outlines.extend(
        own
          .iter()
          .map(|collider| SolidOutline::of_thing(collider, thing, index)),
      );
    }

    outlines.extend(built.iter().map(|collider| SolidOutline {
      collider: *collider,
      thing: None,
    }));

    let across = cell_count((side / CELL_METERS).ceil()).max(1);
    let mut cells = vec![Vec::new(); across * across];
    let mut overhanging = Vec::new();

    for (place, outline) in outlines.iter().enumerate() {
      let place = u32::try_from(place).unwrap_or(u32::MAX);
      let (half_x, half_z) = outline.collider.half_extent();
      let (west, east) = (outline.collider.x - half_x, outline.collider.x + half_x);
      let (north, south) = (outline.collider.z - half_z, outline.collider.z + half_z);

      if west < 0.0 || north < 0.0 || east > side || south > side {
        overhanging.push(place);
      }

      for row in Self::cell_of(north, across)..=Self::cell_of(south, across) {
        for column in Self::cell_of(west, across)..=Self::cell_of(east, across) {
          if let Some(cell) = cells.get_mut(row * across + column) {
            cell.push(place);
          }
        }
      }
    }

    Ok(Self {
      outlines,
      side,
      across,
      cells,
      overhanging,
    })
  }

  /// The cell a distance along the chunk's side falls in, held to the cells there are:
  /// a point beyond an edge counts with the cell at that edge.
  fn cell_of(meters: f64, across: usize) -> usize {
    cell_count((meters / CELL_METERS).floor()).min(across - 1)
  }

  /// Every outline, thing by thing in the chunk's own order.
  #[must_use]
  pub fn outlines(&self) -> &[SolidOutline] {
    &self.outlines
  }

  /// Every outline that may reach within `reach` meters of the place (`x`, `z`), in
  /// meters from this chunk's north-west corner, and some that do not: those of the
  /// cells the place's box touches, and for a place outside the chunk those that
  /// overhang its edge. An outline in more than one cell may be given more than once.
  fn near(&self, x: f64, z: f64, reach: f64) -> impl Iterator<Item = &SolidOutline> {
    let outside = x < 0.0 || z < 0.0 || x > self.side || z > self.side;
    // The place's own box misses the chunk altogether: nothing inside it is in reach.
    let apart =
      x + reach < 0.0 || z + reach < 0.0 || x - reach > self.side || z - reach > self.side;
    let overhanging = self.overhanging.iter().filter(move |_| outside);
    let rows = Self::cell_of(z - reach, self.across)..=Self::cell_of(z + reach, self.across);
    let columns = Self::cell_of(x - reach, self.across)..=Self::cell_of(x + reach, self.across);
    let in_cells = rows
      .filter(move |_| !apart)
      .flat_map(move |row| {
        columns
          .clone()
          .map(move |column| row * self.across + column)
      })
      .filter_map(|cell| self.cells.get(cell))
      .flatten();

    overhanging
      .chain(in_cells)
      .filter_map(|place| self.outlines.get(usize::try_from(*place).ok()?))
  }

  /// What stops `walker` with its middle at (`x`, `z`), in meters from this chunk's
  /// north-west corner, and its feet `feet` meters above sea level; `None` when nothing
  /// of this chunk does. The point may lie outside the chunk: what overhangs the chunk's
  /// edge, or stands close inside it, stops a walker in the next one.
  #[must_use]
  pub fn first_hit(&self, x: f64, z: f64, feet: f64, walker: &Walker) -> Option<SolidHit> {
    self
      .near(x, z, walker.radius)
      .find(|outline| outline.stops(x, z, feet, walker))
      .map(|outline| SolidHit {
        way_out: outline.way_out(x, z, walker.radius),
        thing: outline.thing,
        round: matches!(outline.collider.shape, ColliderShape::Round { .. }),
      })
  }

  /// Height of the highest thing of this chunk that bears `walker` standing with its
  /// middle at (`x`, `z`), in meters from the chunk's north-west corner, and its feet
  /// `feet` meters above sea level: a floor, a step, a low stone. In meters above sea
  /// level; `None` where it stands on nothing of this chunk.
  #[must_use]
  pub fn floor_under(&self, x: f64, z: f64, feet: f64, walker: &Walker) -> Option<f64> {
    self
      .near(x, z, 0.0)
      .filter(|outline| outline.bears(x, z, feet, walker))
      .map(SolidOutline::top)
      .reduce(f64::max)
  }
}
