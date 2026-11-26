//! `rules::interiors::dungeon::DungeonLayout` against
//! `renderer/interiors/dungeon/layout.js`. Bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::interiors::dungeon::{DungeonLayout, GRID};

/// Levels in the `layoutDungeon` group of `dungeon-layout.json`.
const LEVELS: usize = 68;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("dungeon-layout").group_names(),
    ["layoutDungeon"]
  );
}

#[test]
fn a_level_is_as_many_cells_across() {
  let constants = Fixture::tracked("dungeon-layout").extra("constants");

  assert_eq!(
    i32::try_from(constants.field("GRID").count()).unwrap(),
    GRID
  );
}

#[test]
fn a_level_is_laid_out_the_same_and_leaves_its_draw_where_the_javascript_does() {
  Fixture::tracked("dungeon-layout").check("layoutDungeon", LEVELS, |args| {
    let mut layout = DungeonLayout::new(args[0].count(), args[1].count());
    let open: String = (0..GRID)
      .flat_map(|cy| (0..GRID).map(move |cx| (cx, cy)))
      .map(|(cx, cy)| if layout.open_at(cx, cy) { '.' } else { '#' })
      .collect();
    let rooms: JsValue = layout
      .rooms
      .iter()
      .map(|room| {
        JsValue::object([
          ("x", room.x.into()),
          ("y", room.y.into()),
          ("w", room.w.into()),
          ("h", room.h.into()),
        ])
      })
      .collect();

    JsValue::object([
      ("open", open.as_str().into()),
      ("rooms", rooms),
      ("next", layout.rng.next_f64().into()),
    ])
  });
}
