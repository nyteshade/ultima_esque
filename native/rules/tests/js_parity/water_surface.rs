//! `rules::water_surface` against `renderer/water-surface.js`.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::water_surface::{
  CHOP_FROM, CHOP_RANGE, CLEARER_STRAIGHT_DOWN, DEFAULT_COLOR, DEFAULT_OPACITY, GLANCE_POWER,
  ICE_COLOR, ICE_ROUGHNESS, OPACITY_AT_A_GLANCE, SHEEN, SHEEN_IN_RAIN, SKY_SHARE, SWELL,
  SWELL_HEIGHT, SurfaceState, SwellWave, WATER_CELLS, WATER_SPAN_MOST, WATER_SPAN_SHARE,
  WAVE_DRIFT, WAVE_STRENGTH, WAVE_STRENGTH_IN_RAIN, WAVE_TILE, WaterGrid, sea_rise_at,
  sea_surface_at, swell_at, swell_most, swell_waves, wave_offset, wave_tile,
};

/// Cases in each group of `water-surface.json`, as `npm run fixtures` reports them.
const WATER_GRID_CASES: usize = 4;
/// See [`WATER_GRID_CASES`].
const SNAPPED_CASES: usize = 24;
/// See [`WATER_GRID_CASES`].
const SWELL_WAVES_CASES: usize = 4;
/// See [`WATER_GRID_CASES`].
const WAVE_TILE_CASES: usize = 8;
/// See [`WATER_GRID_CASES`].
const SWELL_AT_CASES: usize = 876;
/// See [`WATER_GRID_CASES`].
const SEA_RISE_AT_CASES: usize = 2892;
/// See [`WATER_GRID_CASES`].
const SEA_SURFACE_AT_CASES: usize = 2160;
/// See [`WATER_GRID_CASES`].
const WAVE_OFFSET_CASES: usize = 396;
/// See [`WATER_GRID_CASES`].
const SURFACE_STATE_CASES: usize = 109;

/// One wave of the swell as the JavaScript writes it.
fn wave(wave: &SwellWave) -> JsValue {
  JsValue::object([
    ("east", wave.east.into()),
    ("south", wave.south.into()),
    ("rate", wave.rate.into()),
    ("weight", wave.weight.into()),
  ])
}

/// A list of numbers as the JavaScript writes it.
fn list(numbers: &[f64]) -> JsValue {
  numbers.iter().copied().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("water-surface").group_names(),
    [
      "seaRiseAt",
      "seaSurfaceAt",
      "snappedToGrid",
      "surfaceState",
      "swellAt",
      "swellWaves",
      "waterGrid",
      "waveOffset",
      "waveTile"
    ]
  );
}

#[test]
fn the_figures_the_shader_takes_are_the_javascript_ones() {
  let constants = Fixture::tracked("water-surface").extra("constants");
  let same = |name: &str, value: f64| {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  };

  same("SWELL_HEIGHT", SWELL_HEIGHT);
  same("SWELL_MOST", swell_most());
  same("WAVE_TILE", WAVE_TILE);
  same("WATER_SPAN_SHARE", WATER_SPAN_SHARE);
  same("WATER_SPAN_MOST", WATER_SPAN_MOST);
  same("WATER_CELLS", f64::from(WATER_CELLS));
  same("CHOP_FROM", CHOP_FROM);
  same("CHOP_RANGE", CHOP_RANGE);
  same("WAVE_STRENGTH", WAVE_STRENGTH);
  same("WAVE_STRENGTH_IN_RAIN", WAVE_STRENGTH_IN_RAIN);
  same("SHEEN", SHEEN);
  same("SHEEN_IN_RAIN", SHEEN_IN_RAIN);
  same("ICE_ROUGHNESS", ICE_ROUGHNESS);
  same("SKY_SHARE", SKY_SHARE);
  same("GLANCE_POWER", GLANCE_POWER);
  same("CLEARER_STRAIGHT_DOWN", CLEARER_STRAIGHT_DOWN);
  same("OPACITY_AT_A_GLANCE", OPACITY_AT_A_GLANCE);
  same("DEFAULT_OPACITY", DEFAULT_OPACITY);
  assert!(constants.field("ICE_COLOR").same_as(&list(&ICE_COLOR)));
  assert!(constants.field("WAVE_DRIFT").same_as(&list(&WAVE_DRIFT)));
  assert!(
    constants
      .field("SWELL")
      .same_as(&SWELL.iter().map(wave).collect())
  );
  assert_eq!(
    constants.field("DEFAULT_COLOR").text(),
    hex_text(DEFAULT_COLOR)
  );
}

#[test]
fn the_grid_fits_the_map_as_water_grid_does() {
  Fixture::tracked("water-surface").check("waterGrid", WATER_GRID_CASES, |args| {
    let grid = WaterGrid::of(args[0].number(), args[1].number());

    JsValue::object([
      ("cells", f64::from(grid.cells).into()),
      ("across", grid.across.into()),
      ("along", grid.along.into()),
    ])
  });
}

#[test]
fn the_grid_moves_a_whole_cell_at_a_time() {
  Fixture::tracked("water-surface").check("snappedToGrid", SNAPPED_CASES, |args| {
    WaterGrid::snapped(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn the_swell_has_the_same_three_waves_on_every_map() {
  Fixture::tracked("water-surface").check("swellWaves", SWELL_WAVES_CASES, |args| {
    swell_waves(args[0].number(), args[1].number())
      .iter()
      .map(wave)
      .collect()
  });
}

#[test]
fn the_swell_rises_and_falls_as_swell_at_does() {
  // Compared within the one tolerance: three sines are summed.
  Fixture::tracked("water-surface").check_close("swellAt", SWELL_AT_CASES, |args| {
    let [x, z, seconds, width, depth] = [0, 1, 2, 3, 4].map(|index: usize| args[index].number());

    swell_at(x, z, seconds, width, depth).into()
  });
}

#[test]
fn the_sea_stands_where_sea_rise_at_says() {
  Fixture::tracked("water-surface").check_close("seaRiseAt", SEA_RISE_AT_CASES, |args| {
    let [x, z, seconds, tide, width, depth] =
      [0, 1, 2, 3, 4, 5].map(|index: usize| args[index].number());

    sea_rise_at(x, z, seconds, tide, width, depth).into()
  });
}

#[test]
fn the_surface_is_drawn_where_sea_surface_at_says() {
  Fixture::tracked("water-surface").check_close("seaSurfaceAt", SEA_SURFACE_AT_CASES, |args| {
    let [x, z, seconds, tide, width, depth] =
      [0, 1, 2, 3, 4, 5].map(|index: usize| args[index].number());

    sea_surface_at(x, z, seconds, tide, width, depth).into()
  });
}

#[test]
fn the_drawn_surface_meets_the_swell_at_the_grids_corners_and_runs_straight_between() {
  let (width, depth) = (5120.0, 5120.0);
  let grid = WaterGrid::of(width, depth);
  let (seconds, tide) = (421.5, 0.14);
  let rise =
    |i: f64, j: f64| sea_rise_at(i * grid.across, j * grid.along, seconds, tide, width, depth);
  let drawn =
    |i: f64, j: f64| sea_surface_at(i * grid.across, j * grid.along, seconds, tide, width, depth);

  for (i, j) in [(0.0, 0.0), (37.0, 61.0), (-3.0, 12.0)] {
    // At a corner the two are the same number.
    assert_eq!(
      drawn(i, j).to_bits(),
      rise(i, j).to_bits(),
      "corner {i},{j}"
    );
    // Half way along the cut from the south-west corner to the north-east one it is the
    // mean of those two, whatever the swell is doing between them.
    let cut = (rise(i, j + 1.0) + rise(i + 1.0, j)) / 2.0;

    assert!((drawn(i + 0.5, j + 0.5) - cut).abs() < 1e-12, "cut {i},{j}");
    // And along the cell's north side, the mean of that side's two corners.
    let side = (rise(i, j) + rise(i + 1.0, j)) / 2.0;

    assert!((drawn(i + 0.5, j) - side).abs() < 1e-12, "side {i},{j}");
  }
}

#[test]
fn the_small_waves_repeat_and_drift_the_same() {
  let fixture = Fixture::tracked("water-surface");

  fixture.check("waveTile", WAVE_TILE_CASES, |args| {
    wave_tile(args[0].number()).into()
  });
  fixture.check("waveOffset", WAVE_OFFSET_CASES, |args| {
    let [x, z, seconds, across, along] = [0, 1, 2, 3, 4].map(|index: usize| args[index].number());

    list(&wave_offset(x, z, seconds, across, along))
  });
}

#[test]
fn rain_and_wind_do_the_same_to_the_surface() {
  Fixture::tracked("water-surface").check("surfaceState", SURFACE_STATE_CASES, |args| {
    let state = SurfaceState::under(args[0].number(), args[1].number());

    JsValue::object([
      ("chop", state.chop.into()),
      ("waveStrength", state.wave_strength.into()),
      ("sheen", state.sheen.into()),
    ])
  });
}
