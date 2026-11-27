//! Which patches of ground cover are kept, and how much of one a frame can show.

use render::{
  CellKey, CellSight, FAR_KEPT, FAR_REACH_RADII, FarBlocks, GrassTier, cell_share, cover_fade,
  kept_share,
};
use rules::grass::{BLADE_WIDTH, GrassCell, RADIUS};

/// The cell of a map its wanted size divides, as Meridian's is: 8 m each way.
const CELL: GrassCell = GrassCell::WANTED;

/// A sight from the avatar's own height at the focus, in a picture 1080 pixels high
/// through 45 degrees.
fn sight_at(focus: [f64; 2]) -> CellSight {
  CellSight {
    focus,
    eye: [focus[0], 1.75, focus[1]],
    picture_height_pixels: 1080.0,
    half_height_tangent: (45.0_f64.to_radians() / 2.0).tan(),
  }
}

#[test]
fn the_tiers_share_out_the_ranks_and_the_far_one_reaches_four_radii() {
  let (near, far) = (GrassTier::Near.ranks(), GrassTier::Far.ranks());

  assert_eq!(far.start, 0.0);
  assert_eq!(far.end, near.start);
  assert_eq!(far.end, FAR_KEPT);
  assert_eq!(near.end, 1.0);
  assert_eq!(GrassTier::Near.span_meters(CELL), [CELL.width, CELL.depth]);
  assert_eq!(GrassTier::Far.span_meters(CELL), [32.0, 32.0]);
  assert_eq!(GrassTier::Near.reach_meters(), RADIUS);
  assert_eq!(GrassTier::Far.reach_meters(), RADIUS * FAR_REACH_RADII);
  // The same nine patches each way from the focus's own: 64 m in cells, 256 m in blocks.
  assert_eq!(GrassTier::Near.fill_patches(CELL), 9.0);
  assert_eq!(GrassTier::Far.fill_patches(CELL), 9.0);
}

#[test]
fn the_far_field_is_asked_for_all_at_once_nearest_first_and_then_no_more() {
  let mut blocks = FarBlocks::of(CELL);
  let first = blocks.step(4040.0, 3680.0);

  assert_eq!(first.built.len(), 19 * 19);
  assert!(first.dropped.is_empty());
  assert_eq!(blocks.count(), 19 * 19);
  // The focus's own block first: 4040 m east is block 126, whose first cell is 504.
  assert_eq!(first.built[0], [504, 460]);
  // Every block is named by its north-west cell, a multiple of four.
  assert!(
    first
      .built
      .iter()
      .all(|block| block[0] % 4 == 0 && block[1] % 4 == 0)
  );

  let apart = |block: &CellKey| {
    ((block[0] - 504) / 4)
      .abs()
      .max(((block[1] - 460) / 4).abs())
  };

  assert!(
    first
      .built
      .windows(2)
      .all(|pair| apart(&pair[0]) <= apart(&pair[1]))
  );
  assert_eq!(apart(first.built.last().unwrap()), 9);

  let again = blocks.step(4041.0, 3681.0);

  assert!(again.built.is_empty() && again.dropped.is_empty());
}

#[test]
fn stepping_over_a_blocks_edge_and_back_throws_nothing_away() {
  let mut blocks = FarBlocks::of(CELL);

  blocks.step(4040.0, 3680.0);

  // One block east: a new column comes within reach, and the column left behind is kept.
  let east = blocks.step(4040.0 + 32.0, 3680.0);

  assert_eq!(east.built.len(), 19);
  assert!(east.dropped.is_empty());

  let back = blocks.step(4040.0, 3680.0);

  assert!(back.built.is_empty() && back.dropped.is_empty());

  // Two blocks east, the first column is beyond the margin and goes.
  let further = blocks.step(4040.0 + 64.0, 3680.0);

  assert_eq!(further.built.len(), 19);
  assert_eq!(further.dropped.len(), 19);
  assert!(further.dropped.iter().all(|block| block[0] == 504 - 9 * 4));

  // A leap across the map leaves nothing of the old field.
  let leap = blocks.step(-900.0, 100.0);

  assert_eq!(leap.built.len(), 19 * 19);
  assert_eq!(
    leap.dropped.len(),
    blocks.count() + leap.dropped.len() - 19 * 19
  );
  assert_eq!(blocks.count(), 19 * 19);
  // West of the map's edge the blocks are still named by multiples of four.
  assert!(leap.built.iter().all(|block| block[0].rem_euclid(4) == 0));
  assert_eq!(leap.built[0], [-116, 12]);
}

#[test]
fn a_focus_that_is_nowhere_changes_nothing() {
  let mut blocks = FarBlocks::of(CELL);

  blocks.step(0.0, 0.0);

  for (x, z) in [
    (f64::NAN, 0.0),
    (0.0, f64::INFINITY),
    (f64::NEG_INFINITY, f64::NAN),
  ] {
    let step = blocks.step(x, z);

    assert!(step.built.is_empty() && step.dropped.is_empty());
  }

  assert_eq!(blocks.count(), 19 * 19);
}

#[test]
fn a_patch_shows_whole_at_the_focus_and_nothing_beyond_its_tiers_reach() {
  let focus = [4040.0, 3680.0];
  let sight = sight_at(focus);
  let here = [505, 460];

  for tier in GrassTier::ALL {
    let own = here.map(|cell: i32| cell.div_euclid(tier.span_cells()) * tier.span_cells());

    assert_eq!(
      cell_share((tier, own), CELL, 20.0, 21.5, BLADE_WIDTH, &sight),
      1.0
    );
  }

  // A cell wholly beyond the rule's radius holds no clump that still stands there: all
  // that do are the far field's.
  for cells_off in [9, 12, 30] {
    let share = kept_share(cell_share(
      (GrassTier::Near, [here[0] + cells_off, here[1]]),
      CELL,
      20.0,
      21.5,
      BLADE_WIDTH,
      &sight,
    ));

    assert!(
      share <= GrassTier::Near.ranks().start,
      "{cells_off} cells off"
    );
  }

  // A block beyond the far reach shows nothing; one inside it shows the far share.
  let block = |blocks_off: i32| {
    cell_share(
      (GrassTier::Far, [504 + blocks_off * 4, 460]),
      CELL,
      20.0,
      21.5,
      BLADE_WIDTH,
      &sight,
    )
  };

  assert_eq!(block(9), 0.0);
  assert_eq!(kept_share(block(3)), FAR_KEPT);
  assert!(block(7) > 0.0 && kept_share(block(7)) < FAR_KEPT);
}

#[test]
fn no_place_in_a_patch_shows_more_than_the_patch_is_said_to() {
  let focus = [4040.0, 3680.0];
  let sight = sight_at(focus);
  let mut checked = 0;

  for tier in GrassTier::ALL {
    for across in -10..=10 {
      for down in -10..=10 {
        let span = tier.span_cells();
        let key = [504 + across * span, 460 + down * span];
        let [wide, deep] = tier.span_meters(CELL);
        let most = cell_share((tier, key), CELL, 20.0, 21.5, BLADE_WIDTH, &sight);

        for east in 0..=4 {
          for south in 0..=4 {
            let at = [
              f64::from(key[0]) * CELL.width + wide * f64::from(east) / 4.0,
              f64::from(key[1]) * CELL.depth + deep * f64::from(south) / 4.0,
            ];
            let there = cover_fade((at[0] - focus[0]).hypot(at[1] - focus[1]));

            assert!(there <= most + 1e-12, "{tier:?} {key:?} at {at:?}");
            checked += 1;
          }
        }
      }
    }
  }

  assert_eq!(checked, 2 * 21 * 21 * 25);
}

#[test]
fn from_high_above_a_patch_is_not_drawn_at_all() {
  let focus = [4040.0, 3680.0];
  let own = (GrassTier::Near, [505, 460]);
  let from = |height: f64| {
    cell_share(
      own,
      CELL,
      20.0,
      21.5,
      BLADE_WIDTH,
      &CellSight {
        eye: [focus[0], height, focus[1]],
        ..sight_at(focus)
      },
    )
  };

  // A blade 7.5 cm wide, widened at most twice, is half a pixel wide 391 m off in this
  // picture and a quarter of one at 782 m; the patch's tops are 21.5 m up.
  assert_eq!(from(100.0), 1.0);
  assert_eq!(from(400.0), 1.0);
  assert!(from(600.0) > 0.0 && from(600.0) < 1.0);
  assert_eq!(from(900.0), 0.0);
}
