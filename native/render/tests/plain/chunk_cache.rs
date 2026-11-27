//! The built chunks that are kept, the budget they are kept to, and which are let go.

use render::{ChunkCache, ChunkCoord, ChunkGrid, GroundReach};
use world::Manifest;

use super::meridian::meridian;

/// Meridian's manifest with one change made to it.
fn changed(change: impl FnOnce(&mut Manifest)) -> Manifest {
  let mut manifest = meridian().manifest.clone();
  change(&mut manifest);

  manifest
}

/// A cache of numbers, each chunk holding its own position, with these positions kept.
fn cache_of(chunk_count: usize, budget: usize, kept: &[usize]) -> ChunkCache<usize> {
  let mut cache = ChunkCache::new(chunk_count, budget);

  for position in kept {
    cache.keep(*position, *position);
  }

  cache
}

/// The whole chunks' reach of a grid of Meridian, in tiles, and the budget it gives.
fn whole_reach(grid: &ChunkGrid) -> (f64, usize) {
  let reach = GroundReach::of(&meridian().manifest, grid);

  (
    reach.whole_meters() / grid.tile_meters(),
    reach.chunk_budget(grid),
  )
}

#[test]
fn the_budget_is_the_most_chunks_one_view_can_hold() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let (view, budget) = whole_reach(&grid);
  let mut most = 0;
  let mut foci = 0;
  let chunk = f64::from(grid.chunk_tiles());
  // The view and half a chunk either way, in whole chunks rounded up: however the focus
  // sits against the chunk lines, no more chunk centres than that fit on either axis.
  let window = ((2.0 * view + chunk) / chunk).ceil();

  assert!(window * chunk < f64::from(grid.map_tiles().0));
  assert_eq!(budget, grid.most_in_view(view));
  assert_eq!(f64::from(u32::try_from(budget).unwrap()), window * window);

  for step_y in 0..33 {
    for step_x in 0..33 {
      let focus = (
        f64::from(step_x) * 3.7 - 9.0,
        f64::from(step_y) * 5.1 + 250.0,
      );

      most = most.max(grid.placements(focus.0, focus.1, view).len());
      foci += 1;
    }
  }

  assert_eq!(foci, 1089);
  assert_eq!(
    most,
    grid.most_in_view(view),
    "the bound is reached, and never passed"
  );
}

#[test]
fn the_most_in_view_follows_the_view_and_never_passes_the_map() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let small = ChunkGrid::new(&changed(|manifest| {
    manifest.width_tiles = 64;
    manifest.vertex_width = 256;
    manifest.height_tiles = 64;
    manifest.vertex_height = 256;
  }))
  .unwrap();

  let all = grid.chunk_count() as usize;
  let small_manifest = changed(|manifest| {
    manifest.width_tiles = 64;
    manifest.vertex_width = 256;
    manifest.height_tiles = 64;
    manifest.vertex_height = 256;
  });

  // A view of nothing still holds the chunk under the camera; 100 tiles reach 7 or 8
  // chunks of 32 tiles; a view wider than the map holds the whole map and no more.
  assert_eq!(grid.chunk_tiles(), 32);
  assert_eq!(grid.most_in_view(0.0), 1);
  assert_eq!(grid.most_in_view(100.0), 8 * 8);
  assert_eq!(grid.most_in_view(1e9), all);
  assert_eq!(grid.most_in_view(f64::INFINITY), all);
  assert_eq!(grid.most_in_view(f64::NAN), 0);
  assert_eq!(grid.most_in_view(-50.0), 0);
  assert_eq!(
    GroundReach::of(&small_manifest, &small).chunk_budget(&small),
    1,
    "half a 2-chunk map less a chunk is no view at all"
  );

  for (focus_x, focus_y) in [(250.0, 130.0), (1.0, 510.0), (-777.25, 4096.5)] {
    assert!(grid.placements(focus_x, focus_y, 100.0).len() <= grid.most_in_view(100.0));
  }
}

#[test]
fn a_chunk_has_one_position_and_one_placement_wherever_it_is_asked_from() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let mut checked = 0;

  for chunk in grid.chunks() {
    let position = grid.index_of(chunk).unwrap();

    assert_eq!(grid.chunk_at(position), Some(chunk));
    checked += 1;
  }

  assert_eq!(checked, grid.chunk_count());
  assert_eq!(grid.chunk_at(grid.chunk_count() as usize), None);
  assert_eq!(grid.chunk_at(usize::MAX), None);

  for placement in grid.placements(100.5, 300.25, grid.copy_reach_tiles()) {
    assert_eq!(grid.placement_of(placement.chunk, 100.5, 300.25), placement);
  }

  // A chunk out of view still has a placement: the chunk half the map away from the middle
  // of the first is half the map less half a chunk off.
  let (width, height) = grid.map_tiles();
  let half = f64::from(grid.chunk_tiles()) / 2.0;
  let far = grid.placement_of(
    ChunkCoord {
      cx: width / grid.chunk_tiles() / 2,
      cy: height / grid.chunk_tiles() / 2,
    },
    half,
    half,
  );

  assert_eq!(
    far.reach_tiles.to_bits(),
    (f64::from(width) / 2.0 - half).to_bits()
  );
}

#[test]
fn a_cache_keeps_what_it_is_given_and_counts_it_once() {
  let mut cache = cache_of(6, 4, &[1, 3]);

  assert_eq!((cache.held(), cache.budget()), (2, 4));
  assert_eq!(cache.get(1), Some(&1));
  assert_eq!(cache.get(0), None);
  assert_eq!(cache.get(6), None, "the map has no such chunk");

  cache.keep(3, 30);
  cache.keep(99, 99);

  assert_eq!(
    cache.held(),
    2,
    "kept again is not kept twice, and off the map is not kept"
  );
  assert_eq!(cache.get(3), Some(&30));
}

#[test]
fn nothing_is_let_go_within_the_budget() {
  let mut cache = cache_of(8, 4, &[0, 1, 2, 3]);

  assert_eq!(cache.let_go(|_| false, |_| 1.0), 0);
  assert_eq!(cache.held(), 4);
}

#[test]
fn over_the_budget_the_furthest_out_of_view_go_first_and_only_as_many_as_needed() {
  let mut cache = cache_of(8, 3, &[0, 1, 2, 3, 4, 5]);
  // Chunks 0 and 1 are in view. Of the rest, 5 is the furthest, then 2, then 4, then 3.
  let reach = |position: usize| [0.0, 1.0, 40.0, 10.0, 20.0, 90.0, 0.0, 0.0][position];
  let gone = cache.let_go(|position| position < 2, reach);

  assert_eq!(gone, 3);
  assert_eq!(cache.held(), 3);
  assert_eq!(
    (0..8)
      .filter(|position| cache.get(*position).is_some())
      .collect::<Vec<_>>(),
    [0, 1, 3]
  );
}

#[test]
fn a_chunk_in_view_is_never_let_go_whatever_the_budget() {
  let mut cache = cache_of(8, 1, &[0, 1, 2, 3, 4]);
  // Four of the five are in view: only the one that is not can go, though the budget is 1.
  let gone = cache.let_go(|position| position != 2, |_| 5.0);

  assert_eq!(gone, 1);
  assert_eq!(cache.held(), 4);
  assert_eq!(cache.get(2), None);
  assert_eq!(
    cache.let_go(|_| true, |_| 5.0),
    0,
    "all in view: nothing more goes"
  );
}

#[test]
fn a_flight_across_meridian_never_holds_more_than_the_budget_and_never_loses_its_view() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let (view, budget) = whole_reach(&grid);
  let mut cache: ChunkCache<()> = ChunkCache::new(grid.chunk_count() as usize, budget);
  let (mut most_held, mut let_go, mut frames) = (0, 0, 0);
  // Four tiles a frame, enough frames to go round the map and some way again.
  let laps_frames = grid.map_tiles().0 / 4 * 5 / 4;

  // East and a little south, more than once round the map.
  for frame in 0..laps_frames {
    let focus = (f64::from(frame) * 4.0, 100.0 + f64::from(frame) * 1.5);
    let placements = grid.placements(focus.0, focus.1, view);
    let mut in_view = vec![false; grid.chunk_count() as usize];

    for placement in &placements {
      let position = grid.index_of(placement.chunk).unwrap();

      in_view[position] = true;
      cache.keep(position, ());
    }

    let_go += cache.let_go(
      |position| in_view[position],
      |position| {
        grid
          .placement_of(grid.chunk_at(position).unwrap(), focus.0, focus.1)
          .reach_tiles
      },
    );

    assert!(cache.held() <= cache.budget());
    assert!(
      placements
        .iter()
        .all(|placement| { cache.get(grid.index_of(placement.chunk).unwrap()).is_some() })
    );
    most_held = most_held.max(cache.held());
    frames += 1;
  }

  assert_eq!(frames, laps_frames);
  assert_eq!(most_held, budget);
  assert!(let_go > 100, "only {let_go} chunks were ever let go");
}
