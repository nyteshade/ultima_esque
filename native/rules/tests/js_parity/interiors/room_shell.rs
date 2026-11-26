//! `rules::interiors::room_sizes` against `renderer/interiors/room-sizes.js`. Bit for
//! bit: the rule calls nothing that V8 and Rust round differently.

use super::support::{numbers, range_refusal};
use fixture_support::{Fixture, JsValue};
use rules::interiors::room_sizes::{
  DOOR_HEIGHT, DOOR_WIDTH, WALL_THICK, beam_rows, flag_grid, flagstone, glass_height, room_walls,
  sill_height, window_rows,
};

/// Cases in each group of `room-shell.json`, as the generator reports them.
const ROWS_CASES: usize = 86;
/// See [`ROWS_CASES`].
const HEIGHT_CASES: usize = 16;
/// See [`ROWS_CASES`].
const FLAG_GRID_CASES: usize = 101;
/// See [`ROWS_CASES`].
const FLAGSTONE_CASES: usize = 126;
/// See [`ROWS_CASES`].
const ROOM_WALLS_CASES: usize = 30;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("room-shell").group_names(),
    [
      "beamRows",
      "flagGrid",
      "flagstone",
      "glassHeight",
      "roomWalls",
      "sillHeight",
      "windowRows"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("room-shell").extra("constants");

  for (name, value) in [
    ("DOOR_WIDTH", DOOR_WIDTH),
    ("DOOR_HEIGHT", DOOR_HEIGHT),
    ("WALL_THICK", WALL_THICK),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn windows_and_beams_stand_at_the_same_places() {
  let fixture = Fixture::tracked("room-shell");

  fixture.check("windowRows", ROWS_CASES, |args| {
    range_refusal(window_rows(args[0].number()), |rows| numbers(&rows))
  });
  fixture.check("beamRows", ROWS_CASES, |args| {
    range_refusal(beam_rows(args[0].number()), |rows| numbers(&rows))
  });
}

#[test]
fn windows_are_as_high_and_as_tall() {
  let fixture = Fixture::tracked("room-shell");

  fixture.check("sillHeight", HEIGHT_CASES, |args| {
    sill_height(args[0].number()).into()
  });
  fixture.check("glassHeight", HEIGHT_CASES, |args| {
    glass_height(args[0].number()).into()
  });
}

#[test]
fn a_floor_is_laid_in_the_same_flagstones() {
  let fixture = Fixture::tracked("room-shell");

  fixture.check("flagGrid", FLAG_GRID_CASES, |args| {
    range_refusal(
      flag_grid(args[0].number(), args[1].number()),
      |(across, down)| JsValue::object([("across", across.into()), ("down", down.into())]),
    )
  });
  fixture.check("flagstone", FLAGSTONE_CASES, |args| {
    let flag = flagstone(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    );

    range_refusal(flag, |flag| {
      JsValue::object([
        ("x", flag.x.into()),
        ("z", flag.z.into()),
        ("w", flag.w.into()),
        ("d", flag.d.into()),
        ("worn", flag.worn.into()),
      ])
    })
  });
}

#[test]
fn a_room_is_closed_in_by_the_same_walls() {
  Fixture::tracked("room-shell").check("roomWalls", ROOM_WALLS_CASES, |args| {
    room_walls(args[0].number(), args[1].number(), args[2].number())
      .into_iter()
      .map(|slab| {
        JsValue::object([
          ("w", slab.w.into()),
          ("h", slab.h.into()),
          ("d", slab.d.into()),
          ("x", slab.x.into()),
          ("y", slab.y.into()),
          ("z", slab.z.into()),
        ])
      })
      .collect()
  });
}
