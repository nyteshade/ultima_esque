//! `world::grid` against `shared/grid.mjs`.

use fixture_support::{Fixture, JsValue};
use world::GridAxis;
use world::grid::{bilinear_grid, bilinear_wrapped};

/// Cases in each group of `grid.json`, as `npm run fixtures` reports them.
const POSITION_CASES: usize = 489;
/// Cases in each `bilinearGrid` group: every position with each of the four ways two
/// axes can wrap or stop.
const OBLONG_CASES: usize = 1604;
/// Cases in the `gridIndex` group.
const INDEX_CASES: usize = 64;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("grid").group_names(),
    [
      "bilinearGridFloat32",
      "bilinearGridUint8",
      "bilinearWrappedFloat32",
      "bilinearWrappedUint8",
      "gridIndex"
    ]
  );
}

#[test]
fn bilinear_wrapped_blends_a_float_grid_across_the_seam() {
  let fixture = Fixture::tracked("grid");
  let size = fixture.extra("size").count();
  let field: Vec<f32> = fixture
    .extra("fields")
    .field("float32")
    .list()
    .iter()
    .map(JsValue::float32)
    .collect();

  fixture.check("bilinearWrappedFloat32", POSITION_CASES, |args| {
    bilinear_wrapped(&field, size, args[0].number(), args[1].number()).into()
  });
}

#[test]
fn bilinear_wrapped_blends_a_byte_grid_across_the_seam() {
  let fixture = Fixture::tracked("grid");
  let size = fixture.extra("size").count();
  let field: Vec<u8> = fixture
    .extra("fields")
    .field("uint8")
    .list()
    .iter()
    .map(JsValue::byte)
    .collect();

  fixture.check("bilinearWrappedUint8", POSITION_CASES, |args| {
    bilinear_wrapped(&field, size, args[0].number(), args[1].number()).into()
  });
}

/// The first rows of one of the fixture's grids, with the two axes they are asked over:
/// `size` across and `oblongRows` down.
fn oblong<T>(fixture: &Fixture, field: &str, read: fn(&JsValue) -> T) -> (Vec<T>, u32, u32) {
  let size = fixture.extra("size").count();
  let rows = fixture.extra("oblongRows").count();
  let values = fixture
    .extra("fields")
    .field(field)
    .list()
    .iter()
    .take(usize::try_from(size * rows).unwrap())
    .map(read)
    .collect();

  (values, size, rows)
}

/// The axis of `size` samples that wraps or stops as a fixture case says.
fn axis(size: u32, wraps: &JsValue) -> GridAxis {
  GridAxis {
    size,
    wraps: wraps.boolean(),
  }
}

#[test]
fn bilinear_grid_blends_an_oblong_float_grid_wrapping_or_stopping_on_each_axis() {
  let fixture = Fixture::tracked("grid");
  let (field, size, rows) = oblong(&fixture, "float32", JsValue::float32);

  fixture.check("bilinearGridFloat32", OBLONG_CASES, |args| {
    bilinear_grid(
      &field,
      axis(size, &args[0]),
      axis(rows, &args[1]),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn bilinear_grid_blends_an_oblong_byte_grid_wrapping_or_stopping_on_each_axis() {
  let fixture = Fixture::tracked("grid");
  let (field, size, rows) = oblong(&fixture, "uint8", JsValue::byte);

  fixture.check("bilinearGridUint8", OBLONG_CASES, |args| {
    bilinear_grid(
      &field,
      axis(size, &args[0]),
      axis(rows, &args[1]),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn a_grid_index_wraps_on_an_axis_that_wraps_and_holds_the_edge_on_one_that_stops() {
  Fixture::tracked("grid").check("gridIndex", INDEX_CASES, |args| {
    axis(args[1].count(), &args[2])
      .index(args[0].number())
      .into()
  });
}

#[test]
fn a_position_beyond_an_edge_that_stops_reads_the_edge_sample() {
  let field: [f32; 6] = [0.5, -1.25, 3.0, 1024.0, -8.0, 0.125];
  let across = |wraps| GridAxis { size: 3, wraps };
  let down = |wraps| GridAxis { size: 2, wraps };
  let at = |wraps_x, wraps_y, x, y| bilinear_grid(&field, across(wraps_x), down(wraps_y), x, y);

  assert_eq!(at(true, true, 2.5, 0.0), 1.75);
  assert_eq!(at(false, true, 2.5, 0.0), 3.0);
  assert_eq!(at(false, true, 1e9, 1.0), 0.125);
  assert_eq!(at(false, true, f64::INFINITY, 1.0), 0.125);
  assert_eq!(at(false, true, -0.5, 1.0), 1024.0);
  assert_eq!(at(false, true, 1.0, 1.5), (-8.0 + -1.25) / 2.0);
  assert_eq!(at(true, false, 1.0, 1.5), -8.0);
  assert_eq!(at(true, false, 1.0, -7.0), -1.25);
  assert!(at(true, false, f64::NAN, 0.0).is_nan());
  assert!(at(true, false, f64::INFINITY, 0.0).is_nan());
}
