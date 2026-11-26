//! Everything one cell of ground cover grows, ready for the GPU.

use std::ops::Range;

use rules::RulesError;
use rules::grass::{CELL, COVER_KINDS, CoverClump, GrassCover};
use world::Manifest;
use world::js_number::round;
use world::wrap::wrap_index;

use super::cover_instance::CoverInstance;
use super::grass_tier::GrassTier;

/// How many kinds of ground cover there are.
const KINDS: usize = COVER_KINDS.len();

/// A cell of ground cover, as its column and row: its west edge is the column times
/// `rules::grass::CELL` meters east, its north edge the row times that south. Not wrapped:
/// a cell past the map's edge grows what the cell it wraps onto grows.
pub type CellKey = [i32; 2];

/// What one patch of ground grows of every kind of ground cover, as the instance buffer
/// stores it: a cell, or a block of cells of the far field (`GrassTier`).
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltCell {
  /// Every clump the patch keeps: all of the first of `rules::grass::COVER_KINDS`, then
  /// all of the second, and so on, each kind in the order of its clumps' ranks. A clump's
  /// root is given from the corner of the patch's north-west cell, which is the cell it
  /// names.
  pub instances: Vec<CoverInstance>,
  /// How many clumps there are of each kind, in the order of `COVER_KINDS`.
  pub counts: [u32; KINDS],
  /// Height of the lowest root, in meters above sea level. Infinite when nothing grows.
  pub low: f64,
  /// Height the tallest clump can reach, in meters above sea level. Minus infinity when
  /// nothing grows.
  pub high: f64,
}

impl BuiltCell {
  /// How many cells the map of `manifest` is across and down. The same sum as `cells` of
  /// `createGrassCover` in `renderer/grass/grass-cover.js`, which the rule keeps to itself.
  #[must_use]
  pub fn cells_across(manifest: &Manifest) -> [f64; 2] {
    [manifest.width_tiles, manifest.height_tiles]
      .map(|tiles| round(f64::from(tiles) * manifest.tile_size_meters / CELL))
  }

  /// Scatters every kind of ground cover over the patch of `tier` whose north-west cell
  /// is `key`, by the rule `cover`, on a map `cells_across` cells across and down
  /// ([`BuiltCell::cells_across`]), and keeps the clumps whose ranks are the tier's
  /// (`GrassTier::ranks`), each kind's in the order of their ranks.
  ///
  /// # Errors
  ///
  /// As `GrassCover::scatter`: the world holds no materials where a clump would root, or
  /// a material there is a terrain the manifest does not list.
  pub fn scatter(
    cover: &GrassCover<'_>,
    cells_across: [f64; 2],
    tier: GrassTier,
    key: CellKey,
  ) -> Result<Self, RulesError> {
    let [column, row] = key.map(f64::from);
    let within = [
      wrap_index(column, cells_across[0]),
      wrap_index(row, cells_across[1]),
    ];
    let ranks = tier.ranks();
    let mut built = Self {
      instances: Vec::new(),
      counts: [0; KINDS],
      low: f64::INFINITY,
      high: f64::NEG_INFINITY,
    };

    for (kind, count) in built.counts.iter_mut().enumerate() {
      let first = built.instances.len();

      for (down, across) in (0..tier.span_cells())
        .flat_map(|down| (0..tier.span_cells()).map(move |across| (down, across)))
      {
        let [east, south] = [across, down].map(|cells| f64::from(cells) * CELL);
        let Some(grown) = cover.scatter(kind, column + f64::from(across), row + f64::from(down))?
        else {
          continue;
        };
        #[expect(
          clippy::cast_precision_loss,
          reason = "a cell holds a few hundred clumps, far below 2^53"
        )]
        let clumps = grown.clumps.len() as f64;

        built.instances.extend(
          grown
            .clumps
            .iter()
            .zip(0_u32..)
            // The clumps were scattered at random, so their order is a fair order for
            // them to go in as the cover thins.
            .map(|(clump, turn)| (clump, f64::from(turn) / clumps))
            .filter(|(_clump, rank)| ranks.contains(rank))
            .map(|(clump, rank)| {
              let [x, height, z] = clump.root;
              let placed = CoverClump {
                root: [east + x, height, south + z],
                ..*clump
              };

              CoverInstance::of(&placed, within, rank)
            }),
        );
        built.low = built.low.min(grown.low);
        built.high = built.high.max(grown.high);
      }

      let Some(grown) = built.instances.get_mut(first..) else {
        continue;
      };

      // Several cells' clumps are put in the order of their ranks, so that the first so
      // many of a patch are the ones that stand when the cover has thinned so far.
      grown.sort_by(|a, b| a.rank.total_cmp(&b.rank));
      // A patch's clumps number a few thousand, so the count fits; one that somehow did
      // not would draw the clumps it can count.
      *count = u32::try_from(grown.len()).unwrap_or(u32::MAX);
    }

    Ok(built)
  }

  /// Where the clumps of the kind at `kind` of `COVER_KINDS` are among
  /// [`BuiltCell::instances`]. Empty for a kind there is none of.
  #[must_use]
  pub fn range(&self, kind: usize) -> Range<u32> {
    let first: u32 = self.counts.iter().take(kind).sum();

    first..first + self.counts.get(kind).copied().unwrap_or(0)
  }
}
