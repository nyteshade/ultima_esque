//! `metadata/site-footprints.json` is what the models measure. The world is sited and
//! levelled from that table, so a layout that has grown fails here until the table is
//! written again (`cargo run -p models --example site_footprints -- --write
//! ../metadata/site-footprints.json`) and the world generated again.

#[path = "../examples/site_footprints/table.rs"]
mod table;

use std::fs;
use std::path::Path;

/// Where the table is kept, from this crate's folder.
const TABLE: &str = "../../metadata/site-footprints.json";

#[test]
fn the_written_table_is_what_the_models_measure() {
  let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(TABLE);
  let written = fs::read_to_string(&path)
    .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()));
  let measured = table::table_text().expect("every layout can be measured");

  assert!(
    written == measured,
    "{} is out of step with the models.\nwritten:\n{written}\nmeasured:\n{measured}\nWrite it \
     again with `cargo run -p models --example site_footprints -- --write \
     ../metadata/site-footprints.json`, then `npm run worldgen` and `npm run build:world`.",
    path.display()
  );
}

#[test]
fn every_walled_settlement_has_a_gate_in_its_south_wall_a_walker_fits_through() {
  let rows = table::rows().expect("every layout can be measured");
  let walled: Vec<_> = rows.iter().filter(|row| row.wall.is_some()).collect();

  assert!(
    walled.iter().any(|row| row.model == "town") && walled.iter().any(|row| row.model == "keep"),
    "towns and keeps are walled"
  );

  for row in walled {
    let (middle, width) = row
      .gate
      .unwrap_or_else(|| panic!("{} ({}) is walled and has no gate", row.model, row.variant));
    let (plan_width, _) = row.plan.expect("a walled settlement has a plan");

    assert!(
      width >= 2.0 * models::WALKER_RADIUS,
      "{}: gateway of {width} m",
      row.model
    );
    assert!(
      middle.abs() + width / 2.0 < plan_width / 2.0,
      "{}: gateway at {middle} m is not in its south wall",
      row.model
    );
  }
}

#[test]
fn every_footprint_holds_its_plan() {
  for row in table::rows().expect("every layout can be measured") {
    assert!(row.west_east.0 < row.west_east.1 && row.north_south.0 < row.north_south.1);

    // A walled place's wall is part of what stands: nothing of the plan is outside the
    // measured extent by more than the table's centimetre.
    if let (Some((width, depth)), Some(_)) = (row.plan, row.wall) {
      assert!(row.west_east.0 <= -width / 2.0 + 0.01 && row.west_east.1 >= width / 2.0 - 0.01);
      assert!(row.north_south.0 <= -depth / 2.0 + 0.01 && row.north_south.1 >= depth / 2.0 - 0.01);
    }
  }
}
