//! Which cells of ground cover are kept as the focus moves: which are thrown away for
//! being out of range and which are filled this frame. Mirrors
//! `renderer/grass/grass-cells.js`.

use world::js_number::to_uint32;

use super::grass_cell::GrassCell;

/// How far from the focus ground cover is drawn, in meters. Same value as `RADIUS` in
/// grass-cells.js.
pub const RADIUS: f64 = 64.0;

/// Most cells built in one frame, so fast travel doesn't stall a frame. Same value as
/// `BUILDS_PER_FRAME`.
pub const BUILDS_PER_FRAME: usize = 10;

/// Cells are filled this many cells beyond the radius, so that a cell is there before any
/// of it comes within the radius. Same value as `FILL_MARGIN_CELLS`.
pub const FILL_MARGIN_CELLS: f64 = 1.0;

/// A cell is kept until it is this many cells beyond where cells are filled, so that
/// stepping back and forth over a cell's edge does not throw cells away and fill them
/// again. Same value as `KEEP_MARGIN_CELLS`.
pub const KEEP_MARGIN_CELLS: f64 = 1.0;

/// Cells are filled this many times the reach across, and one more for the middle. Same
/// value as the `* 2` in `createGrassCells`.
const REACH_EACH_WAY: f64 = 2.0;

/// A cell, as its column and row: its west edge is the column times the cell's width east,
/// its north edge the row times the cell's depth south ([`GrassCell`]). Not wrapped.
pub type CellPlace = [f64; 2];

/// What one frame changes: the cells to throw away and the cells to fill.
#[derive(Debug, Clone, PartialEq)]
pub struct CellsStep {
  /// Cells now out of range, oldest first.
  pub dropped: Vec<CellPlace>,
  /// Cells to fill this frame, northmost row first, [`BUILDS_PER_FRAME`] at most.
  pub built: Vec<CellPlace>,
}

/// The cells of ground cover there are: `createGrassCells` in grass-cells.js.
///
/// The cells are kept in the order they were filled, as the JavaScript `Map` keeps them,
/// so that those thrown away come out in the same order. A few hundred are kept at most
/// (the square within reach of the focus), so looking one up by walking the list is cheap.
#[derive(Debug, Clone, PartialEq)]
pub struct GrassCells {
  /// The size of one cell on this map.
  cell: GrassCell,
  /// Every cell kept, oldest first.
  cells: Vec<CellPlace>,
}

impl Default for GrassCells {
  fn default() -> Self {
    Self::new()
  }
}

impl GrassCells {
  /// No cells yet, on a map whose cells are of the size `cell`.
  #[must_use]
  pub fn of(cell: GrassCell) -> Self {
    Self {
      cell,
      cells: Vec::new(),
    }
  }

  /// No cells yet, of the size wanted. Kept for callers written before
  /// [`GrassCells::of`], which is the one to call: this one is right only on a map whose
  /// size [`CELL`](super::CELL) divides.
  #[must_use]
  pub fn new() -> Self {
    Self::of(GrassCell::WANTED)
  }

  /// How many cells are kept.
  #[must_use]
  pub fn count(&self) -> usize {
    self.cells.len()
  }

  /// Moves the focus to `x` meters east and `z` meters south, which need not be wrapped,
  /// and gives the cells to throw away and the cells to fill this frame. A focus that is
  /// not a finite place changes nothing.
  pub fn step(&mut self, x: f64, z: f64) -> CellsStep {
    // How many cells out from the focus's own are filled, east and west, north and south.
    let reach_x = (RADIUS / self.cell.width).ceil() + FILL_MARGIN_CELLS;
    let reach_z = (RADIUS / self.cell.depth).ceil() + FILL_MARGIN_CELLS;
    let cx = (x / self.cell.width).floor();
    let cz = (z / self.cell.depth).floor();
    let mut step = CellsStep {
      dropped: Vec::new(),
      built: Vec::new(),
    };

    // Nothing grows round a focus that is nowhere, and counting cells up to an endless
    // column would never end.
    if !cx.is_finite() || !cz.is_finite() {
      return step;
    }

    let out_of_range = |[ix, iz]: CellPlace| {
      (ix - cx).abs() > reach_x + KEEP_MARGIN_CELLS || (iz - cz).abs() > reach_z + KEEP_MARGIN_CELLS
    };

    step.dropped.extend(
      self
        .cells
        .iter()
        .copied()
        .filter(|&cell| out_of_range(cell)),
    );
    self.cells.retain(|&cell| !out_of_range(cell));

    // Counted by whole steps, each cell worked out from its number: far enough from the
    // start of the map, adding one to a column gives the same column again.
    let columns = to_uint32(reach_x * REACH_EACH_WAY);
    let rows = to_uint32(reach_z * REACH_EACH_WAY);

    for row in 0..=rows {
      for column in 0..=columns {
        if step.built.len() >= BUILDS_PER_FRAME {
          return step;
        }

        let cell = [
          cx - reach_x + f64::from(column),
          cz - reach_z + f64::from(row),
        ];

        // Compared as numbers, which is how the JavaScript's keys compare: two cells
        // have the same key exactly when their columns and rows are equal.
        if !self.cells.contains(&cell) {
          self.cells.push(cell);
          step.built.push(cell);
        }
      }
    }

    step
  }
}
