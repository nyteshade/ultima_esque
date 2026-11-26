//! `rules::grass::GrassCells` against `renderer/grass/grass-cells.js`. Bit for bit.

use super::plane::whole;
use fixture_support::{Fixture, JsValue};
use rules::grass::{
  BUILDS_PER_FRAME, CellPlace, FILL_MARGIN_CELLS, GrassCell, GrassCells, KEEP_MARGIN_CELLS, RADIUS,
};

/// Walks in the `cells` group of `grass.json`: one over cells of the size wanted and one
/// over oblong cells fitted to a map that size does not divide.
const CELL_WALKS: usize = 2;

/// Cells as the list of `[column, row]` pairs JavaScript writes.
fn places(cells: &[CellPlace]) -> JsValue {
  cells
    .iter()
    .map(|cell| cell.iter().copied().map(JsValue::from).collect::<JsValue>())
    .collect()
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("grass").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("BUILDS_PER_FRAME").count()).unwrap(),
    BUILDS_PER_FRAME
  );

  for (name, value) in [
    ("RADIUS", RADIUS),
    ("FILL_MARGIN_CELLS", FILL_MARGIN_CELLS),
    ("KEEP_MARGIN_CELLS", KEEP_MARGIN_CELLS),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn the_same_cells_are_filled_kept_and_thrown_away_as_the_focus_moves() {
  Fixture::tracked("grass").check("cells", CELL_WALKS, |args| {
    let size = args[1].list();
    let mut cells = GrassCells::of(GrassCell {
      width: size[0].number(),
      depth: size[1].number(),
    });

    args[0]
      .list()
      .iter()
      .map(|focus| {
        let focus = focus.list();
        let step = cells.step(focus[0].number(), focus[1].number());

        JsValue::object([
          ("dropped", places(&step.dropped)),
          ("built", places(&step.built)),
          ("kept", whole(cells.count())),
        ])
      })
      .collect()
  });
}
