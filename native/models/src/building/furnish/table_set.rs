//! A table with its benches and what is laid on it.

use std::f64::consts::FRAC_PI_2;

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;

/// The gap between a table's edge and the bench drawn up to it, in metres: knee room.
const BENCH_GAP: f64 = 0.12;

/// How much shorter than its table a bench is, in metres, so its ends clear the legs.
const BENCH_SHORTER: f64 = 0.2;

/// How far along the table from its middle the place settings are, as a share of half
/// its length.
const SETTING_SHARE: f64 = 0.55;

impl Furnisher {
  /// Stands a table with its middle at (`x`, `z`), `length` by `width` metres, its
  /// length along x, or along z if `lengthwise`; a bench along each long side; and a
  /// candle and two place settings on it. Nothing is laid on a table that did not fit.
  /// Returns whether the table was kept.
  pub(super) fn table_set(
    &mut self,
    storey: usize,
    at: (f64, f64),
    size: (f64, f64),
    lengthwise: bool,
  ) -> bool {
    let (length, width) = size;
    let table = if lengthwise {
      Piece::Table {
        width,
        depth: length,
      }
    } else {
      Piece::Table {
        width: length,
        depth: width,
      }
    };
    let top = table.extent().height;
    let bench = Piece::Bench {
      width: length - BENCH_SHORTER,
    };
    let aside = width / 2.0 + BENCH_GAP + bench.extent().half_depth;

    if !self.stand(table, storey, at.0, at.1, 0.0) {
      return false;
    }

    for side in [-1.0, 1.0] {
      let along = side * length / 2.0 * SETTING_SHARE;

      if lengthwise {
        self.stand(bench, storey, at.0 + side * aside, at.1, FRAC_PI_2);
        self.stand_lifted(Piece::Tableware, storey, (at.0, at.1 + along), 0.0, top);
      } else {
        self.stand(bench, storey, at.0, at.1 + side * aside, 0.0);
        self.stand_lifted(Piece::Tableware, storey, (at.0 + along, at.1), 0.0, top);
      }
    }

    self.stand_lifted(Piece::Candle, storey, at, 0.0, top);
    true
  }
}
