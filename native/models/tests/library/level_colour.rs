//! Tests that a model keeps its colour and what it is made of from one level of detail
//! to the next, so that nothing darkens, pales or changes material where a renderer
//! changes level.
//!
//! One test per family of models. A family whose test is `#[ignore]`d has not yet been
//! brought to this rule; the library is done when none is.

use models::{Detail, Lod, Model, Surface, Vec3};

use crate::families::{TREES, assert_neighbouring_levels_agree, rung_name};
use crate::look::Look;

/// How far each channel of a model's mean lit colour may move between two neighbouring
/// levels, as a share of the finer level's brightest channel: one part in eight. The
/// eye tells two patches shown one after the other apart from a difference of about a
/// tenth in lightness; an eighth leaves room for the coarser level's fewer corners
/// sampling the same mottle differently. The first pass's fern went from green to
/// nearly black (a change of nine parts in ten) and its trees to dark lumps.
const COLOUR_SHARE: f64 = 0.125;

/// How far the share of what is seen that is made of any one surface may move between
/// two neighbouring levels: a fifth of the picture. A coarser level leaves small parts
/// out (iron straps, glass, a rope), and what they covered goes to their neighbours;
/// more than a fifth is a material lost or swapped, as when the first pass's hearth
/// lost its masonry from the middle level on and took the renderer's plain grain. Not
/// held at the horizon level, where grain is under a pixel and only colour is seen.
const SURFACE_SHARE: f64 = 0.2;

/// The fewest cells across a model must be, at its largest, for two levels to be
/// compared: the same sixteen pixels as the outline rule's `COMPARED_FROM_CELLS`.
const COMPARED_FROM_CELLS: f64 = 8.0;

/// The fewest samples a view must show of the finer level to be compared: sixteen cells
/// of nine samples each, below which one cell is more than the tolerance.
const FEWEST_CELLS: usize = 144;

/// How many samples across a cell (two pixels of the screen at the level's distance)
/// the look is taken with: three, so that a part narrower than a cell (a tenon's end, a
/// candle's stem) is weighed by its area and not by whether one sample's middle falls
/// on it, which moved a bench's colour by 18%.
const SAMPLES_ACROSS_CELL: f64 = 3.0;

/// The most cells across a model's largest measure: a bound on the work for a whole
/// settlement.
const MOST_CELLS_ACROSS: f64 = 1024.0;

/// The directions looked from: south, east and above.
const VIEWS: [(Vec3, &str); 3] = [(Vec3::Z, "south"), (Vec3::X, "east"), (Vec3::Y, "above")];

/// The surface `surface` is counted with when two levels are compared. A wall's stones
/// and bricks are laid one by one up close, with real joints round each, and take the
/// grain of stone in one piece (`Surface::Stone`); farther off the wall is drawn whole,
/// and its grain paints the same joints (`Surface::Masonry`, `Surface::Brick`). Both are
/// the one material, so they are counted together; the colour rule still holds them to
/// one colour. So are a roof's slates and tiles, and boards, laid one by one of [`Surface::Wood`] up close and drawn as
/// one sheet of planking farther off.
fn kin(surface: Surface) -> Surface {
  match surface {
    Surface::Masonry | Surface::Brick | Surface::Tile => Surface::Stone,
    Surface::Planking | Surface::BoardFloor => Surface::Wood,
    other => other,
  }
}

/// The shares of what shows, `shares` by surface, with each surface's share counted with
/// its kin's (`kin`).
fn by_kin(shares: &[f64]) -> Vec<f64> {
  let mut kin_shares = vec![0.0; shares.len()];

  for surface in Surface::ALL {
    kin_shares[usize::from(kin(surface).id())] += shares[usize::from(surface.id())];
  }

  kin_shares
}

/// Every way `coarse` departs in colour or material from `fine` by more than the rule
/// allows, as sentences; `None` for a pair too small on screen to judge.
fn departures(name: &str, rung: Detail, fine: &Model, coarse: &Model) -> Option<Vec<String>> {
  let cell = rung.smallest_shown();
  let lod = rung_name(rung);
  let fine_box = fine.bounds()?;
  let largest = fine_box.size().into_iter().fold(0.0, f64::max);

  if largest < COMPARED_FROM_CELLS * cell {
    return None;
  }

  let within = coarse
    .bounds()
    .map_or(fine_box, |other| fine_box.joined(&other));
  let cell = (cell / SAMPLES_ACROSS_CELL).max(largest / MOST_CELLS_ACROSS);
  let mut found = Vec::new();

  for (toward_camera, from) in VIEWS {
    let before = Look::of(fine, toward_camera, cell, &within);
    let after = Look::of(coarse, toward_camera, cell, &within);

    if before.covered < FEWEST_CELLS || after.covered == 0 {
      continue;
    }

    let brightest = before.color.into_iter().fold(0.0, f64::max);
    let moved = (0..3)
      .map(|channel| (after.color[channel] - before.color[channel]).abs())
      .fold(0.0, f64::max);

    if moved > COLOUR_SHARE * brightest {
      found.push(format!(
        "{name} at {lod} from the {from}: colour {:.3?} where the finer level shows {:.3?}",
        after.color, before.color
      ));
    }

    // On the horizon a surface's grain is far under a pixel and only colour is seen, so
    // the stand-in there may be made of fewer surfaces.
    if rung.lod == Lod::Horizon {
      continue;
    }

    let (before_kin, after_kin) = (by_kin(&before.surfaces), by_kin(&after.surfaces));

    for surface in Surface::ALL
      .into_iter()
      .filter(|surface| kin(*surface) == *surface)
    {
      let at = usize::from(surface.id());
      let change = after_kin[at] - before_kin[at];

      if change.abs() > SURFACE_SHARE {
        found.push(format!(
          "{name} at {lod} from the {from}: {} is {:.0}% of what shows where the finer level has {:.0}%",
          surface.name(),
          after_kin[at] * 100.0,
          before_kin[at] * 100.0
        ));
      }
    }
  }

  Some(found)
}

#[test]
fn trees_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| TREES.contains(&name), 30, departures);
}

#[test]
fn ground_props_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(
    |name| name.starts_with("prop/") && !TREES.contains(&name),
    20,
    departures,
  );
}

#[test]
fn furniture_keeps_its_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("furniture/"), 40, departures);
}

#[test]
fn landmarks_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("landmark/"), 20, departures);
}

#[test]
fn yard_things_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("yard/"), 20, departures);
}

#[test]
fn buildings_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("building/"), 40, departures);
}

#[test]
fn dungeons_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("dungeon/"), 6, departures);
}

#[test]
fn settlements_keep_their_colour_from_level_to_level() {
  assert_neighbouring_levels_agree(|name| name.starts_with("site/"), 15, departures);
}
