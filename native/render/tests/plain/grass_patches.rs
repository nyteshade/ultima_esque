//! A patch of ground cover as it is built for the GPU, in place and on a worker.

use render::{BuiltCell, CellBuilder, CellKey, FAR_KEPT, GrassTier, PatchKey};
use rules::grass::{CELL, COVER_KINDS, GrassCover};
use world::WorldSampler;

use super::meridian::{meridian, shared_meridian};

/// A cell of Meridian's meadow east of the farmland, at tile 404, 368: 10 m tiles and 8 m
/// cells.
const MEADOW: CellKey = [505, 460];

/// The block of the far field that cell is in.
const MEADOW_BLOCK: CellKey = [504, 460];

/// The rule for Meridian.
fn cover() -> GrassCover<'static> {
  GrassCover::new(meridian(), WorldSampler::new(meridian()).unwrap()).unwrap()
}

/// A patch of Meridian, built in place.
fn built(tier: GrassTier, key: CellKey) -> BuiltCell {
  let across = BuiltCell::cells_across(&meridian().manifest);

  BuiltCell::scatter(&cover(), across, tier, key).unwrap()
}

#[test]
fn meridian_is_640_cells_across_and_down() {
  assert_eq!(
    BuiltCell::cells_across(&meridian().manifest),
    [640.0, 640.0]
  );
}

#[test]
fn every_clump_of_a_cell_is_in_exactly_one_of_the_two_tiers() {
  let rule = cover();
  let [column, row] = MEADOW.map(f64::from);
  let near = built(GrassTier::Near, MEADOW);
  let far = built(GrassTier::Far, MEADOW_BLOCK);
  let mut kinds_grown = 0;

  for kind in 0..COVER_KINDS.len() {
    let Some(grown) = rule.scatter(kind, column, row).unwrap() else {
      assert!(near.range(kind).is_empty());
      continue;
    };
    let range = near.range(kind);
    let kept = &near.instances[range.start as usize..range.end as usize];
    // The block's clumps that root in this cell: the cell is the second across of its
    // block's top row.
    let range = far.range(kind);
    let in_cell = far.instances[range.start as usize..range.end as usize]
      .iter()
      .filter(|clump| {
        (CELL..2.0 * CELL).contains(&f64::from(clump.root[0])) && f64::from(clump.root[2]) < CELL
      })
      .count();

    assert_eq!(kept.len() + in_cell, grown.clumps.len(), "kind {kind}");
    assert!(
      kept
        .iter()
        .all(|clump| GrassTier::Near.ranks().contains(&f64::from(clump.rank)))
    );
    kinds_grown += 1;
  }

  // Grass and flowers both grow in the meadow.
  assert!(kinds_grown >= 2);
  // About a quarter of a cell's clumps stand far off.
  let grass = f64::from(near.counts[0]);
  let whole =
    f64::from(u32::try_from(rule.scatter(0, column, row).unwrap().unwrap().clumps.len()).unwrap());

  assert!(((whole - grass) / whole - FAR_KEPT).abs() < 0.01);
}

#[test]
fn a_patchs_clumps_are_in_the_order_they_go_and_root_inside_it() {
  for (tier, key) in [(GrassTier::Near, MEADOW), (GrassTier::Far, MEADOW_BLOCK)] {
    let patch = built(tier, key);

    assert_eq!(
      patch.instances.len(),
      patch.counts.iter().sum::<u32>() as usize
    );
    assert!(!patch.instances.is_empty());
    assert!(patch.low < patch.high);

    for kind in 0..COVER_KINDS.len() {
      let range = patch.range(kind);
      let clumps = &patch.instances[range.start as usize..range.end as usize];

      assert!(clumps.windows(2).all(|pair| pair[0].rank <= pair[1].rank));
      assert!(clumps.iter().all(|clump| {
        tier.ranks().contains(&f64::from(clump.rank))
          && (0.0..tier.span_meters()).contains(&f64::from(clump.root[0]))
          && (0.0..tier.span_meters()).contains(&f64::from(clump.root[2]))
          && (patch.low..=patch.high).contains(&f64::from(clump.root[1]))
          && clump.cell.map(f64::from) == key.map(f64::from)
      }));
    }
  }
}

#[test]
fn a_patch_past_the_maps_edge_is_the_patch_it_wraps_onto() {
  for (tier, key) in [(GrassTier::Near, MEADOW), (GrassTier::Far, MEADOW_BLOCK)] {
    let here = built(tier, key);

    assert_eq!(built(tier, [key[0] + 640, key[1] - 640]), here);
    assert_eq!(built(tier, [key[0] - 1280, key[1]]), here);
  }
}

#[test]
fn nothing_grows_in_the_desert_or_on_the_snow() {
  // Tiles 472, 196 (desert) and 80, 8 (snow), as cells.
  for key in [[590, 245], [100, 10]] {
    for tier in GrassTier::ALL {
      let patch = built(tier, key.map(|cell: i32| cell.div_euclid(4) * 4));

      assert!(patch.instances.is_empty(), "{tier:?} at {key:?}");
      assert_eq!(patch.counts, [0; 3]);
    }
  }
}

#[test]
fn a_patch_built_on_a_worker_is_the_patch_built_in_place() {
  let builder = CellBuilder::new(&shared_meridian(), 3).unwrap();
  let wanted: Vec<PatchKey> = vec![
    (GrassTier::Near, MEADOW),
    (GrassTier::Far, MEADOW_BLOCK),
    (GrassTier::Near, [MEADOW[0] + 640, MEADOW[1]]),
    (GrassTier::Near, [100, 10]),
    (GrassTier::Far, [-4, 636]),
  ];

  builder.order(wanted.iter().copied());

  let mut answered = Vec::new();

  while let Some((patch, cell)) = builder.wait().unwrap() {
    assert_eq!(cell.unwrap(), built(patch.0, patch.1), "{patch:?}");
    answered.push(patch);
  }

  answered.sort();

  let mut wanted = wanted;

  wanted.sort();
  assert_eq!(answered, wanted);
  assert_eq!(builder.pending(), 0);
  assert!(builder.collect().is_empty());
}

#[test]
fn a_patch_taken_back_before_a_worker_starts_it_is_not_built() {
  let builder = CellBuilder::new(&shared_meridian(), 1).unwrap();
  // Enough blocks ahead of it that the one worker cannot have reached the last.
  let blocks: Vec<PatchKey> = (0..40).map(|at| (GrassTier::Far, [at * 4, 460])).collect();
  let last = (GrassTier::Near, MEADOW);

  builder.order(blocks.iter().copied().chain([last]));
  builder.forget(last);

  let mut answered = Vec::new();

  while let Some((patch, cell)) = builder.wait().unwrap() {
    cell.unwrap();
    answered.push(patch);
  }

  assert_eq!(answered, blocks);
}
