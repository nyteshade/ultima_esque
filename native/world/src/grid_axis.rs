//! One axis of a grid of samples. Mirrors the `GridAxis` typedef, `onAxis` and
//! `gridIndex` in `shared/grid.mjs`.

use crate::js_number::{max, min};
use crate::wrap::wrap_index;

/// One axis of a grid: how many samples lie along it, and what happens at its edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridAxis {
  /// How many samples lie along the axis.
  pub size: u32,
  /// True where the grid repeats along this axis, so the sample after the last is the
  /// first again. False where it stops: beyond either edge the edge sample's value
  /// holds, however far out.
  pub wraps: bool,
}

impl GridAxis {
  /// The position to read at for a position along the axis, in samples: brought onto an
  /// axis that stops at its edges, and left alone on one that wraps, to be wrapped sample
  /// by sample. NaN for a position that is not a number.
  pub(crate) fn on_axis(self, position: f64) -> f64 {
    if self.wraps {
      position
    } else {
      min(self.last(), max(0.0, position))
    }
  }

  /// The sample a whole-number position along the axis names, as the double JavaScript
  /// computes: wrapped on a wrapping axis, and the nearest edge's on one that stops. NaN
  /// for an index that is not a number.
  pub fn index(self, index: f64) -> f64 {
    if self.wraps {
      wrap_index(index, f64::from(self.size))
    } else {
      min(self.last(), max(0.0, index))
    }
  }

  /// The last sample's index, as a double: `size - 1` in grid.mjs.
  fn last(self) -> f64 {
    f64::from(self.size) - 1.0
  }
}
