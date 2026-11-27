//! A table with its benches and what is laid on it.

use std::f64::consts::FRAC_PI_2;

use crate::furniture::Piece;
use crate::number::{real, whole};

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
    let table = Piece::Table {
      width: size.0,
      depth: size.1,
    };

    self.table_set_of(storey, at, table, lengthwise)
  }

  /// As [`Furnisher::table_set`], for any piece that is a table with its length along
  /// its own x: a hall's long table.
  pub(super) fn table_set_of(
    &mut self,
    storey: usize,
    at: (f64, f64),
    table: Piece,
    lengthwise: bool,
  ) -> bool {
    let extent = table.extent();
    let (length, width) = (extent.half_width * 2.0, extent.half_depth * 2.0);
    let bench = Piece::Bench {
      width: length - BENCH_SHORTER,
    };
    let aside = width / 2.0 + BENCH_GAP + bench.extent().half_depth;
    let turn = if lengthwise { FRAC_PI_2 } else { 0.0 };

    if !self.stand(table, storey, at.0, at.1, turn) {
      return false;
    }

    let Some(stood) = self.last() else {
      return false;
    };

    for side in [-1.0, 1.0] {
      let (x, z) = if lengthwise {
        (at.0 + side * aside, at.1)
      } else {
        (at.0, at.1 + side * aside)
      };

      self.stand(bench, storey, x, z, turn);
      self.on(
        &stood,
        Piece::Tableware,
        (side * length / 2.0 * SETTING_SHARE, 0.0),
      );
    }

    self.on(&stood, Piece::Candle, (0.0, 0.0));
    true
  }

  /// Fills a stretch of floor with table sets, one to each bay of `bay` metres (along x
  /// and along z), in rows and columns spread evenly over `region` (west, east, north,
  /// south). Sets that would stand in something's way are left out. Returns how many
  /// tables stood.
  pub(super) fn table_grid(
    &mut self,
    storey: usize,
    region: (f64, f64, f64, f64),
    bay: (f64, f64),
    size: (f64, f64),
    lengthwise: bool,
  ) -> usize {
    let (west, east, north, south) = region;
    let across = whole((east - west) / bay.0);
    let down = whole((south - north) / bay.1);
    let mut stood = 0;

    for row in 0..down {
      for column in 0..across {
        let x = west + (east - west) * (real(column) + 0.5) / real(across);
        let z = north + (south - north) * (real(row) + 0.5) / real(down);

        if self.table_set(storey, (x, z), size, lengthwise) {
          stood += 1;
        }
      }
    }

    stood
  }
}
