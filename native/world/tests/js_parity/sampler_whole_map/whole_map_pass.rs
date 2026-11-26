//! One sweep of the whole-map fixture.

use super::whole_map_fixture::WholeMapFixture;
use serde::Deserialize;
use world::WorldSampler;

/// One sweep over every vertex cell of the map: where in each cell it samples, and the
/// SHA-256 of each row of JavaScript answers.
///
/// The recipe for a sample's position is stated in
/// `tools/fixtures/cases/sampler-whole-map.cases.mjs`, and [`WholeMapPass::position`] is
/// the same arithmetic in the same order. The lists it draws from travel in the fixture.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WholeMapPass {
  /// The sweep's name: `vertices`, `interiors` or `beyond`.
  pub(crate) name: String,
  /// Places inside a cell, as `[across, down]` fractions of one vertex step.
  fractions: Vec<[f64; 2]>,
  /// Added to a sample's pick before choosing its fraction, so two sweeps that share a
  /// list sample different points of the same cell.
  fraction_phase: u32,
  /// Whole maps to move a sample by, as `[across, down]`.
  shifts: Vec<[f64; 2]>,
  /// How many samples JavaScript took in this sweep.
  pub(crate) samples: u64,
  /// Lowercase hex SHA-256 of each row's answers, top row first.
  pub(crate) row_digests: Vec<String>,
}

impl WholeMapPass {
  /// Where the sample for one cell is, in tiles, as `(tx, ty)`.
  fn position(&self, fixture: &WholeMapFixture, ix: u32, iy: u32) -> (f64, f64) {
    let pick = ix + iy * fixture.row_stride;
    let [fx, fy] = self.fractions[one_of(pick + self.fraction_phase, self.fractions.len())];
    let [sx, sy] = self.shifts[one_of(pick, self.shifts.len())];
    let vertices_per_tile = f64::from(fixture.vertices_per_tile);
    let tx = (f64::from(ix) + fx) / vertices_per_tile + sx * f64::from(fixture.width_tiles);
    let ty = (f64::from(iy) + fy) / vertices_per_tile + sy * f64::from(fixture.height_tiles);

    (tx, ty)
  }

  /// The Rust sampler's answers for one row of cells, laid out as the JavaScript lays
  /// them out before hashing: per sample, the height as a little-endian float64, the
  /// blocked value as a little-endian float64, the speed class byte, the terrain byte.
  pub(crate) fn row(
    &self,
    fixture: &WholeMapFixture,
    sampler: &WorldSampler<'_>,
    iy: u32,
  ) -> Vec<u8> {
    let mut bytes = Vec::new();

    for ix in 0..fixture.vertex_width {
      let (tx, ty) = self.position(fixture, ix, iy);

      bytes.extend_from_slice(&sampler.height_at(tx, ty).to_le_bytes());
      bytes.extend_from_slice(&sampler.blocked_at(tx, ty).to_le_bytes());
      bytes.push(
        sampler
          .speed_class_at(tx, ty)
          .expect("a speed class at a finite point"),
      );
      bytes.push(
        sampler
          .terrain_at(tx, ty)
          .expect("a terrain at a finite point"),
      );
    }

    bytes
  }
}

/// Position `pick % length` in a list of `length` entries.
fn one_of(pick: u32, length: usize) -> usize {
  usize::try_from(pick).expect("a pick that fits usize") % length
}
