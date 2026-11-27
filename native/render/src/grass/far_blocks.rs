//! Which blocks of the far field are kept as the focus moves.

use std::collections::BTreeSet;

use rules::grass::{GrassCell, KEEP_MARGIN_CELLS};
use world::js_number::to_int32;

use super::built_cell::CellKey;
use super::grass_tier::GrassTier;

/// What one move of the focus changes: the blocks to throw away and the blocks to fill.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BlocksStep {
  /// Blocks now out of range, each named by its north-west cell.
  pub dropped: Vec<CellKey>,
  /// Blocks to fill, the nearest the focus first.
  pub built: Vec<CellKey>,
}

/// The blocks of the far field there are (`GrassTier::Far`): what `rules::grass::GrassCells`
/// is to the cells near the focus, with the same margins, for patches sixteen times the
/// size reaching four times as far.
///
/// Unlike the rule it asks for every missing block at once: a block is built on another
/// thread, so asking costs the frame nothing, and the nearest are asked for first.
#[derive(Debug, Clone, PartialEq)]
pub struct FarBlocks {
  /// The size of one cell on this map.
  cell: GrassCell,
  /// Every block kept, each named by its north-west cell.
  kept: BTreeSet<CellKey>,
}

impl FarBlocks {
  /// No blocks yet, on a map whose cells are of the size `cell`, as
  /// `rules::grass::GrassCells::of` is made.
  #[must_use]
  pub fn of(cell: GrassCell) -> Self {
    Self {
      cell,
      kept: BTreeSet::new(),
    }
  }

  /// How many blocks are kept.
  #[must_use]
  pub fn count(&self) -> usize {
    self.kept.len()
  }

  /// Moves the focus to `x` meters east and `z` meters south, which need not be within
  /// the map, and gives the blocks to throw away and the blocks to fill. A focus that is
  /// not a finite place changes nothing.
  pub fn step(&mut self, x: f64, z: f64) -> BlocksStep {
    let tier = GrassTier::Far;
    let span = tier.span_cells();
    let mut step = BlocksStep::default();

    if !x.is_finite() || !z.is_finite() {
      return step;
    }

    // The focus's own block, counted in blocks.
    let [wide, deep] = tier.span_meters(self.cell);
    let [column, row] = [x / wide, z / deep].map(|blocks| to_int32(blocks.floor()));
    let reach = to_int32(tier.fill_patches(self.cell));
    let keep = reach + to_int32(KEEP_MARGIN_CELLS);
    let apart = |[west, north]: CellKey| {
      (west.div_euclid(span) - column)
        .abs()
        .max((north.div_euclid(span) - row).abs())
    };

    step.dropped.extend(
      self
        .kept
        .iter()
        .copied()
        .filter(|block| apart(*block) > keep),
    );
    self.kept.retain(|block| apart(*block) <= keep);

    for down in -reach..=reach {
      for across in -reach..=reach {
        let block = [(column + across) * span, (row + down) * span];

        if self.kept.insert(block) {
          step.built.push(block);
        }
      }
    }

    // Nearest first: by how many blocks away the further of its two offsets is.
    step.built.sort_by_key(|block| apart(*block));

    step
  }
}
