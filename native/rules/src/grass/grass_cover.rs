//! What grows in one cell of ground cover: where each clump of grass, stand of flowers
//! and tuft of crop is rooted, how it is turned, how large it is and what colour. Mirrors
//! `createGrassCover` in `renderer/grass/grass-cover.js`.

use std::f64::consts::PI;

use world::js_number::{element, max, min, round, to_int32, to_uint32};
use world::rng::{Mulberry32, hash_ints};
use world::wrap::wrap_index;
use world::{MATERIALS_PER_VERTEX, World, WorldSampler};

use super::cell_cover::{CellCover, CoverClump, TALLEST};
use super::cover_kind::{COVER_KINDS, CoverKind};
use super::grass_cell::GrassCell;
use crate::color::{Rgb, lerp, scale, srgb_to_linear};
use crate::rules_error::RulesError;

/// Colours wildflowers come in, as red, green and blue bytes. Same values as `PETALS` in
/// grass-cover.js.
pub const PETALS: [[u8; 3]; PETAL_COUNT as usize] = [
  [0xf4, 0xf1, 0xe4],
  [0xf2, 0xd2, 0x4a],
  [0xb9, 0x8a, 0xe0],
  [0xe2, 0x59, 0x6a],
  [0xf0, 0x9a, 0x3e],
  [0x7f, 0xa8, 0xe8],
];

/// How many colours wildflowers come in: the length of [`PETALS`].
const PETAL_COUNT: u32 = 6;

/// The green of new growth, which every clump of grass is tinted toward. Same value as
/// `FRESH` (`#86b548`).
pub const FRESH: [u8; 3] = [0x86, 0xb5, 0x48];

/// How far a clump of grass is tinted toward [`FRESH`], 0–1. Same value as `FRESH_SHARE`.
const FRESH_SHARE: f64 = 0.3;

/// Ripe grain. Same value as `RIPE_CROP` (`#d6b95a`).
pub const RIPE_CROP: [u8; 3] = [0xd6, 0xb9, 0x5a];

/// The green crop some plots are under instead. Same value as `GREEN_CROP` (`#5f9a3c`).
pub const GREEN_CROP: [u8; 3] = [0x5f, 0x9a, 0x3c];

/// The terrain worn bare by feet and wheels. Same value as `ROAD`.
const ROAD: &str = "road";

/// How bright a clump is against its tint: from this, by up to [`BRIGHT_RANGE`]. Same
/// values as `DIMMEST` and `BRIGHT_RANGE`.
const DIMMEST: f64 = 0.85;
/// See [`DIMMEST`].
const BRIGHT_RANGE: f64 = 0.35;

/// A clump of grass is this much brighter again than the ground it grows from. Same value
/// as `GRASS_LIFT`.
const GRASS_LIFT: f64 = 1.02;

/// A crop's brightness runs from this, by up to [`CROP_BRIGHT_RANGE`], as the clump's own
/// does. Same values as `CROP_DIMMEST` and `CROP_BRIGHT_RANGE`.
const CROP_DIMMEST: f64 = 0.9;
/// See [`CROP_DIMMEST`].
const CROP_BRIGHT_RANGE: f64 = 0.2;

/// Nothing grows on ground lower than this above mean sea level, in meters: the beach.
/// Same value as `SHORE_BARE_BELOW`.
const SHORE_BARE_BELOW: f64 = 0.35;

/// Nothing grows where the ground rises or falls by more than [`STEEP_RISE`] meters over
/// this many tiles east or south. Same values as `STEEP_RUN` and `STEEP_RISE`.
const STEEP_RUN: f64 = 0.1;
/// See [`STEEP_RUN`].
const STEEP_RISE: f64 = 0.7;

/// Nothing grows where more than this share of the ground is road. Same value as
/// `TRODDEN_BARE_ABOVE`.
const TRODDEN_BARE_ABOVE: f64 = 0.55;

/// Flowers come in drifts this many cells across, all of one colour. Same value as
/// `DRIFT_CELLS`.
const DRIFT_CELLS: f64 = 3.0;

/// How thick a drift of flowers is: from this share of the terrain's own cover, by up to
/// [`DRIFT_RANGE`] more, in one of [`DRIFT_STEPS`] steps. Same values as `DRIFT_THINNEST`,
/// `DRIFT_RANGE` and `DRIFT_STEPS`.
const DRIFT_THINNEST: f64 = 0.25;
/// See [`DRIFT_THINNEST`].
const DRIFT_RANGE: f64 = 0.75;
/// See [`DRIFT_THINNEST`].
const DRIFT_STEPS: u32 = 100;

/// The bits of a drift's hash that say how thick it is start this far up. Same value as
/// `drift >>> 8`.
const DRIFT_THICKNESS_SHIFT: u32 = 8;

/// A flower is of its drift's colour unless its own draw is this or more: then it strays.
/// Same value as `TRUE_TO_DRIFT_BELOW`.
const TRUE_TO_DRIFT_BELOW: f64 = 0.8;

/// Farmland is a patchwork of plots this many tiles across. Same value as `PLOT_TILES`.
const PLOT_TILES: f64 = 2.0;

/// How many kinds of plot there are, told apart by [`PLOT_SALT`]: most under ripe grain,
/// kind [`PLOT_GREEN`] under a green crop [`GREEN_CROP_SCALE`] as tall, and kind
/// [`PLOT_FALLOW`] lying fallow. Same values as `PLOT_KINDS`, `PLOT_SALT`, `PLOT_GREEN`,
/// `PLOT_FALLOW` and `GREEN_CROP_SCALE`.
const PLOT_KINDS: u32 = 6;
/// See [`PLOT_KINDS`].
const PLOT_SALT: i32 = 7717;
/// See [`PLOT_KINDS`].
const PLOT_GREEN: u32 = 4;
/// See [`PLOT_KINDS`].
const PLOT_FALLOW: u32 = 5;
/// See [`PLOT_KINDS`].
const GREEN_CROP_SCALE: f64 = 0.5;

/// The largest stored weight; a vertex's four weights sum to it. Same value as
/// `WEIGHT_MAX`.
const WEIGHT_MAX: f64 = 255.0;

/// A full turn is this many half turns. Same value as the `* 2` in `rng() * Math.PI * 2`.
const HALF_TURNS: f64 = 2.0;

/// What the four terrains stored at a vertex come to for one kind of ground cover.
struct Ground {
  /// How thickly the kind grows there, 0–1.
  grows: f64,
  /// Share of road.
  trodden: f64,
  /// The terrains' colours, weighted and added.
  color: Rgb,
}

/// The rule of what grows in each cell of ground cover: `createGrassCover`.
///
/// A cell's contents depend only on its wrapped map position, so the ground looks the same
/// on every visit and matches across the wrap seam. Flowers grow in drifts of one colour
/// instead of an even mix, as they do in a real meadow.
#[derive(Debug, Clone)]
pub struct GrassCover<'world> {
  /// The world, for the materials at each vertex and the sizes of the map.
  world: &'world World,
  /// Lookups of the ground's height.
  sampler: WorldSampler<'world>,
  /// The size of one cell on this map.
  cell: GrassCell,
  /// Cells across the map and down it.
  cells: [f64; 2],
  /// The green of new growth, in linear light.
  fresh: Rgb,
  /// Ripe grain, in linear light.
  ripe: Rgb,
  /// The green crop, in linear light.
  green_crop: Rgb,
  /// Ground colour per terrain index, in linear light.
  ground: Vec<Rgb>,
  /// Index of the road terrain, if the world has one.
  road: Option<usize>,
  /// For each of [`COVER_KINDS`], how thickly it grows per terrain index.
  covers: Vec<Vec<f64>>,
  /// The colours wildflowers come in, in linear light.
  petals: [Rgb; PETAL_COUNT as usize],
}

impl<'world> GrassCover<'world> {
  /// Makes the rule for a world. `sampler` answers for the same world's heights.
  ///
  /// # Errors
  ///
  /// [`RulesError::World`] when a terrain's colour is not written as `#rrggbb`.
  pub fn new(world: &'world World, sampler: WorldSampler<'world>) -> Result<Self, RulesError> {
    let manifest = &world.manifest;
    let cell = GrassCell::of(manifest);
    // Whole numbers, but for rounding: the cell was fitted to the map.
    let across = |tiles: u32, side: f64| round(f64::from(tiles) * manifest.tile_size_meters / side);

    Ok(Self {
      world,
      sampler,
      cell,
      cells: [
        across(manifest.width_tiles, cell.width),
        across(manifest.height_tiles, cell.depth),
      ],
      fresh: srgb_to_linear(FRESH),
      ripe: srgb_to_linear(RIPE_CROP),
      green_crop: srgb_to_linear(GREEN_CROP),
      ground: manifest
        .terrains
        .iter()
        .map(|terrain| Ok(srgb_to_linear(terrain.color_rgb()?)))
        .collect::<Result<_, RulesError>>()?,
      road: manifest
        .terrains
        .iter()
        .position(|terrain| terrain.id == ROAD),
      covers: COVER_KINDS
        .iter()
        .map(|kind| {
          manifest
            .terrains
            .iter()
            .map(|terrain| kind.cover_on(&terrain.id))
            .collect()
        })
        .collect(),
      petals: PETALS.map(srgb_to_linear),
    })
  }

  /// Adds up the four terrains stored at a vertex for the kind whose cover per terrain is
  /// `cover`.
  fn ground_at(&self, vertex: f64, cover: &[f64]) -> Result<Ground, RulesError> {
    let world = self.world;
    // The grid holds as many vertices as both of its halves hold in full.
    let missing = || RulesError::NoMaterialThere {
      vertex,
      held: world.material_ids.len().min(world.material_weights.len())
        / MATERIALS_PER_VERTEX as usize,
    };
    let mut sum = Ground {
      grows: 0.0,
      trodden: 0.0,
      color: [0.0; 3],
    };

    // Same test as `Number.isInteger(vertex)` in grass-cover.js; a vertex below the grid or
    // past its end reads no element.
    if vertex.trunc() != vertex {
      return Err(missing());
    }

    for slot in 0..MATERIALS_PER_VERTEX {
      let position = vertex * f64::from(MATERIALS_PER_VERTEX) + f64::from(slot);
      let weight = element(&world.material_weights, position).ok_or_else(missing)?;
      let terrain = usize::from(element(&world.material_ids, position).ok_or_else(missing)?);
      let (Some([r, g, b]), Some(grows)) = (self.ground.get(terrain), cover.get(terrain)) else {
        return Err(RulesError::TerrainNotListed {
          index: u8::try_from(terrain).unwrap_or(u8::MAX),
          listed: self.ground.len(),
        });
      };
      let weight = f64::from(weight) / WEIGHT_MAX;

      sum.grows += weight * grows;
      sum.trodden += if self.road == Some(terrain) {
        weight
      } else {
        0.0
      };
      sum.color = [
        sum.color[0] + r * weight,
        sum.color[1] + g * weight,
        sum.color[2] + b * weight,
      ];
    }

    Ok(sum)
  }

  /// The size of one cell of ground cover on this world's map: a cell's west edge is its
  /// column times the width east, its north edge its row times the depth south.
  #[must_use]
  pub fn cell(&self) -> GrassCell {
    self.cell
  }

  /// Fills one cell with one of [`COVER_KINDS`], given as its position in that list (a
  /// position past the end is a kind there is none of, and grows nothing). `ix` and `iz`
  /// are the cell's column and row, which need not be wrapped. `None` if none of it grows
  /// there.
  ///
  /// # Errors
  ///
  /// [`RulesError::NoMaterialThere`] when the world holds no materials where a clump would
  /// root, because the cell is not a finite place or the grids are shorter than the
  /// manifest says; [`RulesError::TerrainNotListed`] when a material there is a terrain
  /// the manifest does not list. The JavaScript throws a `RangeError` in the same words.
  pub fn scatter(&self, kind: usize, ix: f64, iz: f64) -> Result<Option<CellCover>, RulesError> {
    let (Some(cover), Some(kind)) = (self.covers.get(kind), COVER_KINDS.get(kind)) else {
      return Ok(None);
    };
    let manifest = &self.world.manifest;
    let ts = manifest.tile_size_meters;
    let vpt = f64::from(manifest.vertices_per_tile);
    let across = f64::from(manifest.vertex_width);
    let down = f64::from(manifest.vertex_height);
    let [cells_across, cells_down] = self.cells;
    let wx = wrap_index(ix, cells_across);
    let wz = wrap_index(iz, cells_down);
    let mut rng = Mulberry32::new(hash_ints(&[to_int32(wx), to_int32(wz), kind.salt]));
    let drift = hash_ints(&[
      to_int32((wx / DRIFT_CELLS).floor()),
      to_int32((wz / DRIFT_CELLS).floor()),
      kind.salt,
    ]);
    let [smallest, scale_range] = kind.scale;
    let mut grown = CellCover {
      clumps: Vec::new(),
      low: f64::INFINITY,
      high: f64::NEG_INFINITY,
    };

    let cell = self.cell;
    let sea = manifest.sea_level * ts;

    for i in 0..to_uint32(round(cell.width * cell.depth * kind.density)) {
      let lx = rng.next_f64() * cell.width;
      let lz = rng.next_f64() * cell.depth;
      let turn = rng.next_f64() * PI * HALF_TURNS;
      let mut size = smallest + scale_range * rng.next_f64();
      let bright = DIMMEST + BRIGHT_RANGE * rng.next_f64();
      let chance = rng.next_f64();
      let stray = rng.next_f64();
      let tx = (wx * cell.width + lx) / ts;
      let ty = (wz * cell.depth + lz) / ts;
      let height = self.sampler.height_at(tx, ty) * ts;
      let vertex = wrap_index(round(ty * vpt), down) * across + wrap_index(round(tx * vpt), across);
      let ground = self.ground_at(vertex, cover)?;
      let steep = (self.sampler.height_at(tx + STEEP_RUN, ty) * ts - height).abs() > STEEP_RISE
        || (self.sampler.height_at(tx, ty + STEEP_RUN) * ts - height).abs() > STEEP_RISE;
      let thin = if kind.flowers {
        DRIFT_THINNEST
          + DRIFT_RANGE * f64::from((drift >> DRIFT_THICKNESS_SHIFT) % DRIFT_STEPS)
            / f64::from(DRIFT_STEPS)
      } else {
        1.0
      };
      let plot = plot_of(kind, tx, ty);

      if chance >= ground.grows * thin
        || height - sea < SHORE_BARE_BELOW
        || steep
        || ground.trodden > TRODDEN_BARE_ABOVE
        || plot == PLOT_FALLOW
      {
        continue;
      }

      let tint = if kind.flowers {
        // A flower that strays takes the colour its own number picks. The remainder of
        // the sum is the sum of the remainders, which cannot overflow.
        let strays = if stray < TRUE_TO_DRIFT_BELOW { 0 } else { i };
        let petal = (drift % PETAL_COUNT + strays % PETAL_COUNT) % PETAL_COUNT;

        // `petal` is a remainder by the number of petals there are, so it is one of them.
        scale(self.petals[petal as usize], bright)
      } else if kind.crop {
        let sown = if plot == PLOT_GREEN {
          size *= GREEN_CROP_SCALE;
          self.green_crop
        } else {
          self.ripe
        };

        scale(
          sown,
          CROP_DIMMEST + CROP_BRIGHT_RANGE * (bright - DIMMEST) / BRIGHT_RANGE,
        )
      } else {
        scale(
          lerp(ground.color, self.fresh, FRESH_SHARE),
          bright * GRASS_LIFT,
        )
      };

      grown.clumps.push(CoverClump {
        root: [lx, height, lz],
        turn,
        scale: size,
        tint,
      });
      grown.low = min(grown.low, height);
      grown.high = max(grown.high, height + TALLEST);
    }

    Ok((!grown.clumps.is_empty()).then_some(grown))
  }
}

/// Which kind of plot a place on farmland is in, for a kind that is sown in plots; 0 (ripe
/// grain) for one that is not. `tx` and `ty` are in tiles.
fn plot_of(kind: &CoverKind, tx: f64, ty: f64) -> u32 {
  if !kind.crop {
    return 0;
  }

  hash_ints(&[
    to_int32((tx / PLOT_TILES).floor()),
    to_int32((ty / PLOT_TILES).floor()),
    PLOT_SALT,
  ]) % PLOT_KINDS
}
