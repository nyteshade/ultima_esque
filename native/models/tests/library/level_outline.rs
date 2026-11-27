//! Tests that a model keeps its outline from one level of detail to the next, so that
//! nothing jumps where a renderer changes level.
//!
//! One test per family of models. A family whose test is `#[ignore]`d has not yet been
//! brought to this rule; the library is done when none is.

use models::{Bounds, Detail, Model};

use crate::families::{TREES, assert_neighbouring_levels_agree, rung_name};
use crate::silhouette::{Looking, Silhouette};

/// How far a face of a model's bounding box may move between two neighbouring levels,
/// in cells of the comparison (a cell is the coarser level's smallest shown feature,
/// two pixels at the distance where the levels change): two cells, four pixels. A
/// level leaves out what is smaller than a cell, so a box may draw in by a cell at each
/// face; the second cell is the grid's own rounding.
const BOX_SHIFT_CELLS: f64 = 2.0;

/// How far a face of the bounding box may move between two neighbouring levels as a
/// share of the model's largest measure, where that is more than [`BOX_SHIFT_CELLS`]:
/// one part in forty. Scattered growth (leaves, blades, thatch ends) is made of fewer
/// and larger pieces at each level, so the outermost piece is not the same one; at the
/// change the two levels dissolve into each other over a third of a second and a rim
/// that moves by a fortieth of the thing is inside that dissolve's own soft edge.
const BOX_SHIFT_SHARE: f64 = 0.025;

/// How much the area a model covers may change between two neighbouring levels, as a
/// share of the finer level's area, seen from the south, the east and above: one part
/// in ten. Above that a thing visibly swells or thins where the levels change; the
/// first pass's trees changed by a quarter and read as a pop.
const AREA_SHARE: f64 = 0.10;

/// The least change of covered area that counts as a departure whatever share it is,
/// in cells: four cells, sixteen pixels of the screen at the distance where the levels
/// change. A thing that covers only a few cells there (a clump of wheat covers six)
/// cannot change by a tenth in any way the eye could find among sixteen pixels, and on
/// so few samples a tenth is inside the measure's own noise (about 90 sub-samples, one
/// part in ten).
const AREA_SLACK_CELLS: f64 = 4.0;

/// The fewest cells across a model must be, at its largest, for two levels to be
/// compared: eight cells, sixteen pixels. A thing smaller than that at the distance
/// the coarser level starts is already thinning out of the picture (the renderer drops
/// a thing under four pixels), and its outline on so few cells is all rounding.
const COMPARED_FROM_CELLS: f64 = 8.0;

/// How many samples across a cell the covered area is measured with: four, sixteen to
/// the cell, as a renderer's own anti-aliasing weighs a pixel. With one sample a cell,
/// a strip a fifth of a cell wide (a grass blade at the middle level) is counted or
/// missed by chance and the count of a faithful coarser level differs by up to 44%;
/// with sixteen it is counted by its true area.
const SAMPLES_ACROSS_CELL: f64 = 4.0;

/// The most samples across a model's largest measure: enough for any single thing, and
/// a bound on the memory a whole settlement's outline takes (4096 squared samples seen
/// from above).
const MOST_SAMPLES_ACROSS: f64 = 4096.0;

/// The box that holds both boxes.
fn joined(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
  match (a, b) {
    (Some(a), Some(b)) => Some(a.joined(&b)),
    (a, b) => a.or(b),
  }
}

/// Every way `coarse` departs from `fine` by more than the rule allows, as sentences.
fn departures(name: &str, rung: Detail, fine: &Model, coarse: &Model) -> Option<Vec<String>> {
  let cell = rung.smallest_shown();
  let lod = rung_name(rung);
  let (fine_box, coarse_box) = (fine.bounds()?, coarse.bounds());
  let largest = fine_box.size().into_iter().fold(0.0, f64::max);

  if largest < COMPARED_FROM_CELLS * cell {
    return None;
  }

  let mut found = Vec::new();
  let Some(coarse_box) = coarse_box else {
    return Some(vec![format!("{name} at {lod} is empty")]);
  };
  let allowed = (BOX_SHIFT_CELLS * cell).max(BOX_SHIFT_SHARE * largest);

  for axis in 0..3 {
    for (side, fine_at, coarse_at) in [
      ("low", fine_box.min[axis], coarse_box.min[axis]),
      ("high", fine_box.max[axis], coarse_box.max[axis]),
    ] {
      if (fine_at - coarse_at).abs() > allowed {
        found.push(format!(
          "{name} at {lod}: {side} face on axis {axis} moves {:.3} m (allowed {allowed:.3})",
          coarse_at - fine_at
        ));
      }
    }
  }

  let within = joined(Some(fine_box), Some(coarse_box))?;
  let sample = (cell / SAMPLES_ACROSS_CELL).max(largest / MOST_SAMPLES_ACROSS);

  for looking in Looking::ALL {
    let before = Silhouette::of(fine, looking, sample, &within).area();
    let after = Silhouette::of(coarse, looking, sample, &within).area();

    let allowed_change = (AREA_SHARE * before).max(AREA_SLACK_CELLS * cell * cell);

    if before > 0.0 && (after - before).abs() > allowed_change {
      found.push(format!(
        "{name} at {lod} {looking:?}: covers {after:.2} m² where the finer level covers \
         {before:.2} ({:+.0}%)",
        (after - before) / before * 100.0
      ));
    }
  }

  Some(found)
}

/// Fails unless each model whose catalog name `belongs` keeps its outline from each
/// level to the next; `fewest` pairs of levels must have been large enough to compare.
fn assert_family_keeps_its_outline(belongs: impl Fn(&str) -> bool, fewest: usize) {
  assert_neighbouring_levels_agree(belongs, fewest, departures);
}

#[test]
fn trees_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| TREES.contains(&name), 30);
}

#[test]
fn ground_props_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(
    |name| name.starts_with("prop/") && !TREES.contains(&name),
    20,
  );
}

#[test]
fn furniture_keeps_its_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("furniture/"), 40);
}

#[test]
fn landmarks_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("landmark/"), 20);
}

#[test]
fn yard_things_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("yard/"), 20);
}

#[test]
fn buildings_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("building/"), 40);
}

#[test]
fn dungeons_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("dungeon/"), 6);
}

#[test]
fn settlements_keep_their_outline_from_level_to_level() {
  assert_family_keeps_its_outline(|name| name.starts_with("site/"), 15);
}
