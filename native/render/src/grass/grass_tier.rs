//! The two sizes of patch ground cover is kept in.

use std::ops::Range;

use rules::grass::{FILL_MARGIN_CELLS, GrassCell, RADIUS};

use super::built_cell::CellKey;
use super::clump_fade::{FAR_KEPT, FAR_REACH_RADII};

/// A block of the far field is this many cells across: 32 m of cells 8 m wide.
///
/// A patch is drawn or left out whole and is one draw for each kind of cover it holds.
/// Sixteen cells to a block keep the far field, 512 m across, to a few hundred draws,
/// where its cells one by one would be several thousand; and a block is still small
/// enough against the view that leaving out the ones behind the camera saves most of
/// them.
const BLOCK_CELLS: i32 = 4;

/// A patch of ground cover: which of the two sizes it is, and its north-west cell.
pub type PatchKey = (GrassTier, CellKey);

/// One of the two sizes of patch a cell's clumps are kept in, by their rank
/// (`CoverInstance::rank`).
///
/// The clumps that go on standing far from the focus are few and are needed over sixteen
/// times the ground, so they are kept apart from the rest, in larger patches: a clump is
/// in exactly one patch, and nothing changes hands as the focus moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GrassTier {
  /// A cell of the rule's (`rules::grass::GrassCells`), holding the clumps that are gone
  /// by the rule's radius.
  Near,
  /// A block of cells, holding the clumps that stand beyond the radius: the first
  /// `FAR_KEPT` of each cell's by rank.
  Far,
}

impl GrassTier {
  /// Both, in the order they are drawn.
  pub const ALL: [Self; 2] = [Self::Near, Self::Far];

  /// How many cells a patch is across.
  #[must_use]
  pub fn span_cells(self) -> i32 {
    match self {
      Self::Near => 1,
      Self::Far => BLOCK_CELLS,
    }
  }

  /// How far a patch runs east and south, in meters, on a map whose cells are of the size
  /// `cell` (`GrassCell::of` the world's manifest).
  #[must_use]
  pub fn span_meters(self, cell: GrassCell) -> [f64; 2] {
    [cell.width, cell.depth].map(|side| f64::from(self.span_cells()) * side)
  }

  /// The ranks of the clumps a patch holds: from the first, up to but not reaching the
  /// second.
  #[must_use]
  pub fn ranks(self) -> Range<f64> {
    match self {
      Self::Near => FAR_KEPT..1.0,
      Self::Far => 0.0..FAR_KEPT,
    }
  }

  /// How far from the focus this tier's clumps are drawn, in meters.
  #[must_use]
  pub fn reach_meters(self) -> f64 {
    match self {
      Self::Near => RADIUS,
      Self::Far => RADIUS * FAR_REACH_RADII,
    }
  }

  /// How many patches from the focus's own patch are filled each way: as many as hold
  /// the reach, and as many more as the rule fills its cells beyond the radius
  /// (`rules::grass::FILL_MARGIN_CELLS`), so that a patch is there before any of it comes
  /// within reach. On a map whose cells of the size `cell` are not square, as many as the
  /// shorter side needs, both ways.
  #[must_use]
  pub fn fill_patches(self, cell: GrassCell) -> f64 {
    let [east, south] = self.span_meters(cell);

    (self.reach_meters() / east.min(south)).ceil() + FILL_MARGIN_CELLS
  }
}
