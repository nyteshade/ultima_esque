//! The figures of a world's sea, and where its patterns stand at a moment.

use std::f64::consts::TAU;

use render::{Camera, SeaFigures};
use rules::color::srgb_to_linear;
use rules::water_surface::{DEFAULT_COLOR, DEFAULT_OPACITY, WaterGrid, swell_at};

use super::meridian::meridian;

/// How far Meridian runs before it wraps, in meters.
const MERIDIAN_METERS: f64 = 5120.0;

/// How far apart two sines of phases that should be the same turn may be: the last places
/// of a double after a product and a remainder.
const PHASE_TOLERANCE: f64 = 1e-9;

#[test]
fn meridians_sea_is_the_colour_of_its_water_terrain_and_level_with_its_sea_level() {
  let figures = SeaFigures::of(&meridian().manifest).unwrap();

  assert_eq!(figures.map_meters, (MERIDIAN_METERS, MERIDIAN_METERS));
  assert_eq!(figures.sea_level_meters, 0.0);
  assert_eq!(figures.color, srgb_to_linear([0x1f, 0x6a, 0x94]));
  assert_eq!(figures.opacity, 0.8);
  assert_eq!(
    figures.grid,
    WaterGrid::of(MERIDIAN_METERS, MERIDIAN_METERS)
  );
  // A whole number of repeats of the small waves fits the map each way.
  let repeats = MERIDIAN_METERS / figures.wave_tile[0];

  assert_eq!(repeats, repeats.round());
}

#[test]
fn a_world_with_no_water_terrain_gets_the_browser_versions_defaults_and_a_bad_colour_is_refused() {
  let mut manifest = meridian().manifest.clone();

  manifest.terrains.retain(|terrain| terrain.id != "water");

  let figures = SeaFigures::of(&manifest).unwrap();

  assert_eq!(figures.color, srgb_to_linear(DEFAULT_COLOR));
  assert_eq!(figures.opacity, DEFAULT_OPACITY);

  // Another colour and opacity for the water terrain are the sea's: Meridian's own happen
  // to be the defaults.
  let repainted = |color: &str, opacity: f64| {
    let mut manifest = meridian().manifest.clone();

    for terrain in &mut manifest.terrains {
      if let Some(water) = terrain.water.as_mut().filter(|_| terrain.id == "water") {
        water.color = color.to_owned();
        water.opacity = opacity;
      }
    }

    manifest
  };
  let murky = SeaFigures::of(&repainted("#405060", 0.55)).unwrap();

  assert_eq!(murky.color, srgb_to_linear([0x40, 0x50, 0x60]));
  assert_eq!(murky.opacity, 0.55);

  let manifest = repainted("sea green", 0.8);

  let error = SeaFigures::of(&manifest).unwrap_err().to_string();

  assert!(
    error.contains("water") && error.contains("sea green"),
    "{error}"
  );
}

#[test]
fn the_swells_phases_stay_within_a_turn_and_give_the_swell_the_rule_gives() {
  let figures = SeaFigures::of(&meridian().manifest).unwrap();

  for seconds in [0.0, 0.5, 17.25, 3600.0, 86_400.0 * 30.0] {
    let phases = figures.swell_phases(seconds);

    for (east, south) in [(0.0, 0.0), (1234.5, 4321.0), (5119.0, 0.25)] {
      // What the surface's shader adds up, from the phases it is sent.
      let drawn: f64 = figures
        .swell
        .iter()
        .zip(phases)
        .map(|(wave, phase)| wave.weight * (wave.east * east + wave.south * south + phase).sin())
        .sum();
      let ruled = swell_at(east, south, seconds, MERIDIAN_METERS, MERIDIAN_METERS);

      assert!(
        (drawn - ruled).abs() < PHASE_TOLERANCE,
        "{seconds}: {drawn} {ruled}"
      );
    }

    assert!(phases.iter().all(|phase| phase.abs() < TAU), "{phases:?}");
  }
}

#[test]
fn every_drift_stays_within_one_repeat_however_long_the_water_has_moved() {
  let figures = SeaFigures::of(&meridian().manifest).unwrap();

  for seconds in [0.0, 1.0 / 120.0, 99.0, 1e7] {
    let drifts = figures
      .wave_drift(seconds)
      .into_iter()
      .chain(SeaFigures::caustic_drift(seconds));

    for drift in drifts {
      assert!(drift.abs() < 1.0, "{seconds}: {drift}");
    }

    assert!(SeaFigures::lap_phase(seconds).abs() < TAU);
  }

  // The small waves drift east and north at their own rates, from where the browser
  // version's plane puts them at the start: half its span, in repeats.
  let [start_across, start_up] = figures.wave_drift(0.0);
  let [later_across, later_up] = figures.wave_drift(1.0);
  let span = figures.grid.across * f64::from(figures.grid.cells);

  assert!((start_across - (0.5 * span / figures.wave_tile[0]) % 1.0).abs() < PHASE_TOLERANCE);
  assert!(((later_across - start_across).rem_euclid(1.0) - 0.02).abs() < PHASE_TOLERANCE);
  assert!(((later_up - start_up).rem_euclid(1.0) - 0.012).abs() < PHASE_TOLERANCE);
}

#[test]
fn the_surface_is_set_down_on_a_corner_of_its_own_cells_never_more_than_half_a_cell_away() {
  let figures = SeaFigures::of(&meridian().manifest).unwrap();
  let cell = figures.grid.across;

  for (east, south) in [
    (0.0, 0.0),
    (17.3, 5119.9),
    (2560.0, 2560.0),
    (-40.0, 9000.0),
  ] {
    let camera = Camera::new(east, 12.0, south, 0.0, 0.0);
    let [offset_east, offset_south] = figures.grid_offset(&camera);

    assert!(offset_east.abs() <= cell / 2.0 && offset_south.abs() <= cell / 2.0);

    // The middle lands on a whole number of cells from the map's corner, each way...
    for cells in [(east + offset_east) / cell, (south + offset_south) / cell] {
      assert!((cells - cells.round()).abs() < PHASE_TOLERANCE, "{cells}");
    }

    // ...and a whole map further on it lands the same way, since the cells fit the map.
    let lapped = Camera::new(
      east + MERIDIAN_METERS,
      12.0,
      south - MERIDIAN_METERS,
      0.0,
      0.0,
    );
    let [lapped_east, lapped_south] = figures.grid_offset(&lapped);

    assert!((lapped_east - offset_east).abs() < PHASE_TOLERANCE);
    assert!((lapped_south - offset_south).abs() < PHASE_TOLERANCE);
  }
}
