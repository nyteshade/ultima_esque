//! `rules::hedge_rule` against `renderer/hedge-rule.js`.

use fixture_support::{Fixture, JsValue};
use rules::hedge_rule::hedges_at;

/// Cases in the `hedgesAt` group of `hedge-rule.json`, as `npm run fixtures` reports them.
const HEDGES_AT_CASES: usize = 1434;

/// One field the fixture asks about: farmland everywhere, or on the listed tiles only.
struct Field {
  /// True when every tile is farmland.
  everywhere: bool,
  /// The farmland tiles otherwise, as `(column, row)`.
  tiles: Vec<(f64, f64)>,
}

impl Field {
  /// Reads one entry of the fixture's `fields`.
  fn from_fixture(field: &JsValue) -> Self {
    Self {
      everywhere: field.field("everywhere").boolean(),
      tiles: field
        .field("tiles")
        .list()
        .iter()
        .map(|tile| (tile.list()[0].number(), tile.list()[1].number()))
        .collect(),
    }
  }

  /// True for a tile of this field, compared as the case file compares: by `===`, so
  /// signed zeros are the same tile and NaN is no tile.
  fn tilled(&self, tx: f64, ty: f64) -> bool {
    self.everywhere || self.tiles.iter().any(|&(x, y)| x == tx && y == ty)
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("hedge-rule").group_names(), ["hedgesAt"]);
}

#[test]
fn hedges_at_leaves_the_same_gates_and_runs_the_same_hedges() {
  let fixture = Fixture::tracked("hedge-rule");
  let fields: Vec<Field> = fixture
    .extra("fields")
    .list()
    .iter()
    .map(Field::from_fixture)
    .collect();

  fixture.check("hedgesAt", HEDGES_AT_CASES, |args| {
    let field = &fields[args[0].count() as usize];
    let hedges = hedges_at(
      |tx, ty| field.tilled(tx, ty),
      args[1].number(),
      args[2].number(),
    );

    JsValue::object([("west", hedges.west.into()), ("north", hedges.north.into())])
  });
}
