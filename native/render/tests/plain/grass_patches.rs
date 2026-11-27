//! A patch of ground cover as it is built for the GPU, in place and on a worker.

use std::sync::LazyLock;

use render::{
  BuiltCell, CellBuilder, CellKey, ChunkCoord, ChunkThings, FAR_KEPT, GrassTier, PatchKey,
  RenderError, ThingSource,
};
use rules::grass::{COVER_KINDS, GrassCell, GrassCover};
use rules::whereabouts::whereabouts;
use world::WorldSampler;

use super::meridian::{meridian, shared_meridian};

/// The side of one cell of ground cover on Meridian's map, in meters: the same east and
/// south, since the map is square.
fn cell_side() -> f64 {
  let cell = GrassCell::of(&meridian().manifest);

  assert_eq!(cell.width, cell.depth);

  cell.width
}

/// How many cells apart the cells tried for [`meadow`] are, across and down: 64 m, so the
/// cell found is always the second across of its far block's top row, as cell 505, 460
/// was in the world these tests were first written over.
const MEADOW_STRIDE: usize = 8;

/// Where in each stride the cell tried is: one cell across and four down.
const MEADOW_IN_STRIDE: [i32; 2] = [1, 4];

/// A cell of Meridian's meadow, found by rule so that it holds in a world drawn again: the
/// first cell, row by row from the north-west, whose middle is on grass terrain and in
/// which at least two kinds of cover (grass and a flower) grow.
static MEADOW: LazyLock<CellKey> = LazyLock::new(|| {
  let world = meridian();
  let sampler = WorldSampler::new(world).unwrap();
  let rule = cover();
  let [across, down] = BuiltCell::cells_across(&world.manifest);
  let tile = world.manifest.tile_size_meters;

  for row in (MEADOW_IN_STRIDE[1]..).step_by(MEADOW_STRIDE) {
    if f64::from(row) >= down {
      break;
    }

    for column in (MEADOW_IN_STRIDE[0]..).step_by(MEADOW_STRIDE) {
      if f64::from(column) >= across {
        break;
      }

      let (x, y) = (f64::from(column), f64::from(row));
      let middle = (
        (x + 0.5) * cell_side() / tile,
        (y + 0.5) * cell_side() / tile,
      );
      let on_grass = whereabouts(&world.manifest, &sampler, middle.0, middle.1, 0.0)
        .is_ok_and(|place| place.terrain == "grass");
      let kinds = (0..COVER_KINDS.len())
        .filter(|kind| rule.scatter(*kind, x, y).unwrap().is_some())
        .count();

      if on_grass && kinds >= 2 {
        return [column, row];
      }
    }
  }

  panic!("no cell of meadow in the world");
});

/// The cell of [`MEADOW`].
fn meadow() -> CellKey {
  *MEADOW
}

/// The block of the far field that cell is in.
fn meadow_block() -> CellKey {
  [MEADOW[0] - 1, MEADOW[1]]
}

/// The rule for Meridian.
fn cover() -> GrassCover<'static> {
  GrassCover::new(meridian(), WorldSampler::new(meridian()).unwrap()).unwrap()
}

/// A patch of Meridian, built in place.
fn built(tier: GrassTier, key: CellKey) -> BuiltCell {
  let across = BuiltCell::cells_across(&meridian().manifest);

  BuiltCell::scatter(&cover(), across, tier, key, None).unwrap()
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
  let [column, row] = meadow().map(f64::from);
  let near = built(GrassTier::Near, meadow());
  let far = built(GrassTier::Far, meadow_block());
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
        (cell_side()..2.0 * cell_side()).contains(&f64::from(clump.root[0]))
          && f64::from(clump.root[2]) < cell_side()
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
  for (tier, key) in [
    (GrassTier::Near, meadow()),
    (GrassTier::Far, meadow_block()),
  ] {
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
      let [wide, deep] = tier.span_meters(GrassCell::of(&meridian().manifest));

      assert!(clumps.windows(2).all(|pair| pair[0].rank <= pair[1].rank));
      assert!(clumps.iter().all(|clump| {
        tier.ranks().contains(&f64::from(clump.rank))
          && (0.0..wide).contains(&f64::from(clump.root[0]))
          && (0.0..deep).contains(&f64::from(clump.root[2]))
          && (patch.low..=patch.high).contains(&f64::from(clump.root[1]))
          && clump.cell.map(f64::from) == key.map(f64::from)
      }));
    }
  }
}

#[test]
fn a_patch_past_the_maps_edge_is_the_patch_it_wraps_onto() {
  for (tier, key) in [
    (GrassTier::Near, meadow()),
    (GrassTier::Far, meadow_block()),
  ] {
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
  let builder = CellBuilder::new(&shared_meridian(), None, 3).unwrap();
  let wanted: Vec<PatchKey> = vec![
    (GrassTier::Near, meadow()),
    (GrassTier::Far, meadow_block()),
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
  let builder = CellBuilder::new(&shared_meridian(), None, 1).unwrap();
  // Enough blocks ahead of it that the one worker cannot have reached the last.
  let blocks: Vec<PatchKey> = (0..40).map(|at| (GrassTier::Far, [at * 4, 460])).collect();
  let last = (GrassTier::Near, meadow());

  builder.order(blocks.iter().copied().chain([last]));
  builder.forget(last);

  let mut answered = Vec::new();

  while let Some((patch, cell)) = builder.wait().unwrap() {
    cell.unwrap();
    answered.push(patch);
  }

  assert_eq!(answered, blocks);
}

/// A land whose western half of every cell, the first four meters, is paved over.
struct HalfPaved;

impl ThingSource for HalfPaved {
  fn chunk(&self, _chunk: ChunkCoord) -> Result<ChunkThings, RenderError> {
    Err(RenderError::Things("nothing stands here".to_owned()))
  }

  fn built_on(&self, east_meters: f64, _south_meters: f64) -> Result<bool, RenderError> {
    Ok(east_meters.rem_euclid(cell_side()) < cell_side() / 2.0)
  }
}

#[test]
fn nothing_grows_where_the_land_is_built_on_and_the_rest_keeps_its_turn() {
  let across = BuiltCell::cells_across(&meridian().manifest);

  for (tier, key) in [
    (GrassTier::Near, meadow()),
    (GrassTier::Far, meadow_block()),
  ] {
    let open = built(tier, key);
    // Asked from past the map's edge, where a clump's place must still be given within it.
    let paved = BuiltCell::scatter(
      &cover(),
      across,
      tier,
      [key[0] + 640, key[1]],
      Some(&HalfPaved),
    )
    .unwrap();
    let kept: Vec<_> = open
      .instances
      .iter()
      .filter(|clump| f64::from(clump.root[0]).rem_euclid(cell_side()) >= cell_side() / 2.0)
      .copied()
      .collect();

    assert!(!kept.is_empty() && kept.len() < open.instances.len());
    assert_eq!(paved.instances, kept, "{tier:?}");
    assert_eq!(paved.counts.iter().sum::<u32>() as usize, kept.len());
  }
}
