//! Everything one cell of ground cover grows, ready for the GPU.

use std::ops::Range;

use rules::grass::{COVER_KINDS, CoverClump, GrassCell, GrassCover};
use world::Manifest;
use world::js_number::round;
use world::wrap::wrap_index;

use super::cover_instance::CoverInstance;
use super::grass_tier::GrassTier;
use crate::render_error::RenderError;
use crate::things::ThingSource;

/// How many kinds of ground cover there are.
const KINDS: usize = COVER_KINDS.len();

/// A cell of ground cover, as its column and row: its west edge is the column times
/// width of a cell on its map east, its north edge the row times a cell's depth south
/// (`rules::grass::GrassCell`). Not wrapped:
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
    let cell = GrassCell::of(manifest);
    let tile = manifest.tile_size_meters;

    [
      round(f64::from(manifest.width_tiles) * tile / cell.width),
      round(f64::from(manifest.height_tiles) * tile / cell.depth),
    ]
  }

  /// Scatters every kind of ground cover over the patch of `tier` whose north-west cell
  /// is `key`, by the rule `cover`, on a map `cells_across` cells across and down
  /// ([`BuiltCell::cells_across`]), and keeps the clumps whose ranks are the tier's
  /// (`GrassTier::ranks`), each kind's in the order of their ranks. A clump rooted where
  /// `land` says the ground is built on (`ThingSource::built_on`: under a floor, a paved
  /// way or a wall) is left out; with no `land` nothing is built on. A clump keeps the
  /// rank the rule's scatter gave it whichever of its neighbours are left out.
  ///
  /// # Errors
  ///
  /// [`RenderError::Rules`] as `GrassCover::scatter`: the world holds no materials where
  /// a clump would root, or a material there is a terrain the manifest does not list; or
  /// whatever `land` answers with when it cannot say.
  pub fn scatter(
    cover: &GrassCover<'_>,
    cells_across: [f64; 2],
    tier: GrassTier,
    key: CellKey,
    land: Option<&dyn ThingSource>,
  ) -> Result<Self, RenderError> {
    let [column, row] = key.map(f64::from);
    let within = [
      wrap_index(column, cells_across[0]),
      wrap_index(row, cells_across[1]),
    ];
    let ranks = tier.ranks();
    let cell = cover.cell();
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
        let [east, south] = [f64::from(across) * cell.width, f64::from(down) * cell.depth];
        let Some(grown) = cover.scatter(kind, column + f64::from(across), row + f64::from(down))?
        else {
          continue;
        };
        #[expect(
          clippy::cast_precision_loss,
          reason = "a cell holds a few hundred clumps, far below 2^53"
        )]
        let clumps = grown.clumps.len() as f64;

        // The clumps were scattered at random, so their order is a fair order for them
        // to go in as the cover thins.
        for (clump, rank) in grown
          .clumps
          .iter()
          .zip(0_u32..)
          .map(|(clump, turn)| (clump, f64::from(turn) / clumps))
          .filter(|(_clump, rank)| ranks.contains(rank))
        {
          let [x, height, z] = clump.root;
          let placed = CoverClump {
            root: [east + x, height, south + z],
            ..*clump
          };

          // Asked by the clump's place within the map, in meters from its north-west
          // corner.
          if let Some(land) = land
            && land.built_on(
              within[0] * cell.width + east + x,
              within[1] * cell.depth + south + z,
            )?
          {
            continue;
          }

          built
            .instances
            .push(CoverInstance::of(&placed, within, rank));
        }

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
