//! The ground colour at one vertex. Mirrors `groundColor` in
//! `renderer/terrain/ground-color.js`, figure for figure and in its order of operations.

use world::World;
use world::js_number::{TWO_POW_32, max, min, pow, sin, to_int32};
use world::noise::{fbm, smoothstep};
use world::rng::hash_ints;

use super::blend::{Blend, blend};
use super::ground_cover::GroundCover;
use super::ground_palette::GroundPalette;
use crate::color::{lerp, scale};
use crate::rules_error::RulesError;
use crate::whereabouts::{SNOW_LINE_AT_EQUATOR, SNOW_LINE_DROP};

/// Where the share of soil is kept in `surface`. Same value as `surface[2]`.
const SOIL: usize = 2;
/// Tiles across one patch of drier or lusher growth. Same value as `widthTiles / 8`.
const PATCH_TILES: f64 = 8.0;
/// Octaves and seed of the growth patches. Same values as `fbm(u, v, cycles, 3, 4401)`.
const PATCH_OCTAVES: u32 = 3;
/// See [`PATCH_OCTAVES`].
const PATCH_SEED: f64 = 4401.0;
/// Rock starts to show where the normal leans this far from upright (1 less its vertical
/// part), and is bare at the second. Same values as `smoothstep(0.14, 0.4, 1 - normalY)`.
const STEEP_FROM: f64 = 0.14;
/// See [`STEEP_FROM`].
const STEEP_FULL: f64 = 0.4;
/// How far ground under the sea is pulled toward the shore's colour. Same value as `0.7`.
const SEABED_SHORE_SHARE: f64 = 0.7;
/// Depth at which the seabed is fully the deep colour, in meters. Same value as `/ 14`.
const DEEP_AT_METERS: f64 = 14.0;
/// Exponent that darkens the seabed quickly near the shore and slowly further down. Same
/// value as the `0.7` in `Math.pow`.
const DEPTH_CURVE: f64 = 0.7;
/// Green less blue, times this, is how much the ground grows, 0–1. Same value as `* 5`.
const GROWTH_GAIN: f64 = 5.0;
/// How far the driest patch is pulled toward the dry colour. Same value as `0.55`.
const DRY_SHARE: f64 = 0.55;
/// How much the lushest patch is darkened. Same value as `0.3`.
const LUSH_SHADE: f64 = 0.3;
/// How far ground at the waterline is pulled toward the shore's colour. Same value as
/// both `0.85`s.
const BEACH_SHARE: f64 = 0.85;
/// The beach reaches from the first of these heights to the second, in meters above the
/// sea. Same values as both `smoothstep(0.05, 0.4, height)`.
const BEACH_FROM: f64 = 0.05;
/// See [`BEACH_FROM`].
const BEACH_TO: f64 = 0.4;
/// Share of field above which the ground is drawn ploughed. Same value as `tilled > 0.4`.
const PLOUGHED_FROM: f64 = 0.4;
/// Tiles along one side of a plot. Same value as the `/ 2` in `gx / vpt / 2`.
const PLOT_TILES: f64 = 2.0;
/// Salt of the plot hash. Same value as `7717`.
const PLOT_SALT: i32 = 7717;
/// A plot is one of this many kinds by its hash. Same value as `% 6`.
const PLOT_KINDS: u32 = 6;
/// The kind of plot that lies fallow. Same value as `plot === 5`.
const FALLOW_PLOT: u32 = 5;
/// How far a fallow plot is pulled toward bare earth. Same value as `0.8`.
const FALLOW_SHARE: f64 = 0.8;
/// Furrows run across in plots of even kind and down in the others, one vertex in this
/// many dark. Same value as both `% 2`s.
const FURROW_EVERY: f64 = 2.0;
/// See [`FURROW_EVERY`], for the whole-number kind of a plot.
const FURROW_WAYS: u32 = 2;
/// How much a furrow darkens the ground. Same value as `0.16`.
const FURROW_SHADE: f64 = 0.16;
/// Share of road from which a track shows, and at which it is fully worn. Same values as
/// `smoothstep(0.62, 0.82, trodden)`.
const TRACK_FROM: f64 = 0.62;
/// See [`TRACK_FROM`].
const TRACK_FULL: f64 = 0.82;
/// A track is at least this much its own colour, and the noise adds up to the second.
/// Same values as `0.75 + 0.25 * fbm(…)`.
const TRACK_BASE: f64 = 0.75;
/// See [`TRACK_BASE`].
const TRACK_NOISE: f64 = 0.25;
/// The track noise is this many times finer than the growth patches, with these octaves
/// and seed. Same values as `fbm(u, v, cycles * 40, 2, 4447)`.
const TRACK_DETAIL: f64 = 40.0;
/// See [`TRACK_DETAIL`].
const TRACK_OCTAVES: u32 = 2;
/// See [`TRACK_DETAIL`].
const TRACK_SEED: f64 = 4447.0;
/// How dark the darkest band of rock is. Same value as `0.32`.
const BAND_SHADE: f64 = 0.32;
/// A band's darkness is this plus this times a sine. Same value as both `0.5`s.
const BAND_HALF: f64 = 0.5;
/// Bands of rock repeat with height at this rate, in radians per meter. Same value as
/// `height * 1.3`.
const BAND_PER_METER: f64 = 1.3;
/// How far the growth patches shift the bands, in radians. Same value as `patch * 6`.
const BAND_PATCH_SHIFT: f64 = 6.0;
/// The equator is this share of the way down the map. Same value as `v - 0.5`.
const EQUATOR: f64 = 0.5;
/// Distance from the equator as a share of the map, times this, is latitude 0–1.
const LATITUDE_SPAN: f64 = 2.0;
/// How far the growth patches move the snow line, and over what height the snow comes
/// in, both in meters. Same value as `9 * patch` and `snowLine + 9`.
const SNOW_LINE_RAGGED: f64 = 9.0;
/// Snow holds where the normal's vertical part is above the first and fully at the
/// second. Same values as `smoothstep(0.12, 0.4, normalY)`.
const SNOW_HOLDS_FROM: f64 = 0.12;
/// See [`SNOW_HOLDS_FROM`].
const SNOW_HOLDS_FULL: f64 = 0.4;
/// How far the waterline is pulled toward wet sand, the height it is strongest at and
/// how far either side it reaches, in meters. Same values as `0.6`, `height + 0.05` and
/// `smoothstep(0, 0.3, …)`.
const WET_SHARE: f64 = 0.6;
/// See [`WET_SHARE`].
const WET_BELOW: f64 = 0.05;
/// See [`WET_SHARE`].
const WET_REACH: f64 = 0.3;
/// The same three for the line of foam. Same values as `0.45`, `height + 0.02` and
/// `smoothstep(0, 0.09, …)`.
const FOAM_SHARE: f64 = 0.45;
/// See [`FOAM_SHARE`].
const FOAM_BELOW: f64 = 0.02;
/// See [`FOAM_SHARE`].
const FOAM_REACH: f64 = 0.09;
/// Share of molten terrain from which the ground glows, and at which it glows fully.
/// Same values as `surface[3] > 0.55` and `smoothstep(0.55, 0.95, …)`.
const GLOW_FROM: f64 = 0.55;
/// See [`GLOW_FROM`].
const GLOW_FULL: f64 = 0.95;
/// The glow is at least this, and the noise adds up to the second. Same values as
/// `0.35 + 0.65 * …`.
const GLOW_BASE: f64 = 0.35;
/// See [`GLOW_BASE`].
const GLOW_NOISE: f64 = 0.65;
/// The glow noise is this many times finer than the growth patches, with these octaves
/// and seed, and is lifted by the last. Same values as `fbm(u, v, cycles * 6, 2, 4423)
/// + 0.35`.
const GLOW_DETAIL: f64 = 6.0;
/// See [`GLOW_DETAIL`].
const GLOW_OCTAVES: u32 = 2;
/// See [`GLOW_DETAIL`].
const GLOW_SEED: f64 = 4423.0;
/// See [`GLOW_DETAIL`].
const GLOW_LIFT: f64 = 0.35;
/// Each vertex is this bright at least, and its own hash adds up to the second. Same
/// values as `0.92 + 0.16 * …`.
const GRAIN_BASE: f64 = 0.92;
/// See [`GRAIN_BASE`].
const GRAIN_RANGE: f64 = 0.16;
/// Salt of the per-vertex hash. Same value as `9173`.
const GRAIN_SALT: i32 = 9173;

/// Works out the ground colour at one vertex, and what the ground there is made of.
///
/// The colour blends the four strongest terrain types by their stored weights, then adds
/// broad patches of drier and lusher growth, sand near sea level, furrows on ploughed
/// land, a worn track on a road, banded rock on steep slopes, snow on high ground, darker
/// seabed with depth, wet sand and a line of foam at the water's edge, and a little
/// per-vertex variation.
///
/// `vertex` is the vertex's row-major position in the world's grid, `height` its height
/// in meters on the scale the world's sea level is given on (the rule takes the world's
/// own sea level from it, so the shore, the seabed and the snow line are where the sea is
/// and not at height 0) and `normal_y` the vertical part of the unit surface normal
/// there. The answer goes through `Math.pow` and `Math.sin` in the JavaScript, so it can
/// differ from it in the last places.
///
/// # Errors
///
/// [`RulesError::NoMaterialThere`] when the world holds no materials for that vertex, and
/// [`RulesError::TerrainNotListed`] when one of them names a terrain the palette lacks.
/// The JavaScript throws a `RangeError` with the same words in both cases.
pub fn ground_color(
  world: &World,
  palette: &GroundPalette,
  vertex: f64,
  height: f64,
  normal_y: f64,
) -> Result<GroundCover, RulesError> {
  let Blend {
    color: mut out,
    mut surface,
    trodden,
    boggy,
    tilled,
  } = blend(world, palette, vertex)?;
  // How far the vertex stands above mean sea level, in meters: below zero is seabed.
  let above = height - world.manifest.sea_level * world.manifest.tile_size_meters;
  let n = f64::from(world.manifest.vertex_width);
  let (gx, gy) = (vertex % n, (vertex / n).floor());
  let (u, v) = (gx / n, gy / n);
  let cycles = f64::from(world.manifest.width_tiles) / PATCH_TILES;
  let patch = fbm(u, v, cycles, PATCH_OCTAVES, PATCH_SEED);
  let steep = smoothstep(STEEP_FROM, STEEP_FULL, 1.0 - normal_y);
  let mut snowy = 0.0;
  // The edge of a marsh pool is mud, not a beach.
  let shore = lerp(palette.sand, palette.mud, boggy);

  if above < 0.0 {
    out = lerp(out, shore, SEABED_SHORE_SHARE);
    out = lerp(
      out,
      palette.deep,
      pow(min(1.0, -above / DEEP_AT_METERS), DEPTH_CURVE),
    );
  } else {
    let growth = min(1.0, max(0.0, (out[1] - out[2]) * GROWTH_GAIN));

    out = lerp(out, palette.dry, max(0.0, patch) * DRY_SHARE * growth);
    out = scale(out, 1.0 + min(0.0, patch) * LUSH_SHADE * growth);
    out = lerp(
      out,
      shore,
      BEACH_SHARE * (1.0 - smoothstep(BEACH_FROM, BEACH_TO, above)),
    );

    if tilled > PLOUGHED_FROM {
      // Ploughed land shows its furrows, running one way or the other by plot, and a
      // fallow plot is bare earth.
      let vpt = f64::from(world.manifest.vertices_per_tile);
      let plot = hash_ints(&[
        to_int32((gx / vpt / PLOT_TILES).floor()),
        to_int32((gy / vpt / PLOT_TILES).floor()),
        PLOT_SALT,
      ]) % PLOT_KINDS;
      let along = if plot.is_multiple_of(FURROW_WAYS) {
        gx
      } else {
        gy
      };
      let furrow = along % FURROW_EVERY;
      let fallow = if plot == FALLOW_PLOT {
        FALLOW_SHARE * tilled
      } else {
        0.0
      };

      out = lerp(out, palette.fallow, fallow);
      out = scale(out, 1.0 - FURROW_SHADE * tilled * furrow);
    }

    // A road is a worn track down the middle of its tile, with a grassy verge.
    let track = smoothstep(TRACK_FROM, TRACK_FULL, trodden);

    if track > 0.0 {
      let worn = fbm(u, v, cycles * TRACK_DETAIL, TRACK_OCTAVES, TRACK_SEED);

      out = lerp(
        out,
        palette.track,
        track * (TRACK_BASE + TRACK_NOISE * worn),
      );
      surface[SOIL] = max(surface[SOIL], track);
    }

    out = lerp(out, palette.rock, steep);
    out = scale(
      out,
      1.0
        - steep
          * BAND_SHADE
          * (BAND_HALF + BAND_HALF * sin(height * BAND_PER_METER + patch * BAND_PATCH_SHIFT)),
    );

    // The snow line comes down toward the poles and its edge is ragged. Snow doesn't hold
    // on the steepest faces.
    let latitude = (v - EQUATOR).abs() * LATITUDE_SPAN;
    let snow_line = SNOW_LINE_AT_EQUATOR - SNOW_LINE_DROP * latitude + SNOW_LINE_RAGGED * patch;

    snowy = smoothstep(snow_line, snow_line + SNOW_LINE_RAGGED, above)
      * smoothstep(SNOW_HOLDS_FROM, SNOW_HOLDS_FULL, normal_y);
    out = lerp(out, palette.snow, snowy);
  }

  out = lerp(
    out,
    palette.wet,
    WET_SHARE * (1.0 - smoothstep(0.0, WET_REACH, (above + WET_BELOW).abs())),
  );
  out = lerp(
    out,
    palette.foam,
    FOAM_SHARE * (1.0 - boggy) * (1.0 - smoothstep(0.0, FOAM_REACH, (above + FOAM_BELOW).abs())),
  );

  let beach = if above < 0.0 {
    1.0
  } else {
    BEACH_SHARE * (1.0 - smoothstep(BEACH_FROM, BEACH_TO, above))
  };
  let bare = if above < 0.0 { 0.0 } else { steep };
  let [rock, sand, soil, heat] = surface;
  let glow = if heat > GLOW_FROM {
    let flicker = fbm(u, v, cycles * GLOW_DETAIL, GLOW_OCTAVES, GLOW_SEED);

    smoothstep(GLOW_FROM, GLOW_FULL, heat)
      * (GLOW_BASE + GLOW_NOISE * max(0.0, flicker + GLOW_LIFT))
  } else {
    0.0
  };
  let grain = f64::from(hash_ints(&[to_int32(vertex), GRAIN_SALT])) / TWO_POW_32;

  Ok(GroundCover {
    color: scale(out, GRAIN_BASE + GRAIN_RANGE * grain),
    surface: [
      max(rock * (1.0 - beach), bare) * (1.0 - snowy),
      max(sand * (1.0 - steep), beach * (1.0 - steep)) * (1.0 - boggy),
      max(soil * (1.0 - steep) * (1.0 - beach), boggy * beach),
      glow,
    ],
  })
}
