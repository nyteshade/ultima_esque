//! Chunk meshes built on other threads.

use render::{ChunkBuilder, ChunkCoord, ChunkGrid, ChunkMesh};
use rules::GroundPalette;

use super::meridian::{meridian, shared_meridian};

/// A builder over Meridian with this many workers, and what it builds from.
fn builder(workers: usize) -> (ChunkBuilder, ChunkGrid, GroundPalette) {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let palette = GroundPalette::new(&meridian().manifest).unwrap();
  let builder = ChunkBuilder::new(&shared_meridian(), grid, &palette, workers).unwrap();

  (builder, grid, palette)
}

/// Waits for every ordered chunk and returns them in the order they came.
fn all_of(builder: &ChunkBuilder) -> Vec<(ChunkCoord, ChunkMesh)> {
  let mut built = Vec::new();

  while let Some((chunk, mesh)) = builder.wait().unwrap() {
    built.push((chunk, mesh.unwrap()));
  }

  built
}

#[test]
fn this_machine_gets_at_least_one_worker() {
  assert!(ChunkBuilder::workers_for_this_machine() >= 1);
}

#[test]
fn a_mesh_built_on_a_worker_is_the_mesh_built_in_place() {
  let (builder, grid, palette) = builder(3);
  let wanted = [
    ChunkCoord { cx: 2, cy: 3 },
    ChunkCoord { cx: 15, cy: 0 },
    ChunkCoord { cx: 7, cy: 7 },
    ChunkCoord { cx: 0, cy: 15 },
    ChunkCoord { cx: 11, cy: 4 },
  ];

  builder.order(wanted);

  let built = all_of(&builder);

  assert_eq!(built.len(), wanted.len());
  assert_eq!(builder.pending(), 0);

  for (chunk, mesh) in &built {
    assert!(wanted.contains(chunk));
    assert_eq!(
      *mesh,
      ChunkMesh::build(meridian(), &grid, &palette, *chunk).unwrap(),
      "chunk {chunk:?}"
    );
  }
}

#[test]
fn with_nothing_ordered_there_is_nothing_to_wait_for_or_collect() {
  let (builder, _, _) = builder(1);

  assert_eq!(builder.pending(), 0);
  assert!(builder.collect().is_empty());
  assert!(builder.wait().unwrap().is_none());
}

#[test]
fn a_new_order_replaces_the_old_one_and_a_chunk_is_never_built_twice() {
  let (builder, _, _) = builder(1);
  let first: Vec<ChunkCoord> = (0..16).map(|cx| ChunkCoord { cx, cy: 9 }).collect();
  let second = [ChunkCoord { cx: 4, cy: 2 }, ChunkCoord { cx: 5, cy: 2 }];

  builder.order(first.clone());
  // One worker cannot have started more than a few of sixteen before the order changes.
  builder.order(second);
  builder.order(second);

  let built: Vec<ChunkCoord> = all_of(&builder)
    .into_iter()
    .map(|(chunk, _)| chunk)
    .collect();
  let from_first = built.iter().filter(|chunk| first.contains(chunk)).count();

  assert!(second.iter().all(|chunk| built.contains(chunk)));
  assert!(from_first < first.len(), "the first order was not replaced");
  assert_eq!(built.len(), from_first + second.len(), "{built:?}");

  for (position, chunk) in built.iter().enumerate() {
    assert!(
      !built[..position].contains(chunk),
      "{chunk:?} was built twice"
    );
  }
}

#[test]
fn a_chunk_ordered_again_while_it_is_being_built_is_built_once() {
  let (builder, _, _) = builder(2);
  let chunk = ChunkCoord { cx: 9, cy: 9 };

  let mut built = Vec::new();
  let mut orders = 0;

  // As a frame loop does: the same order every frame until the chunk arrives. A mesh
  // takes far longer to build than an order takes to give, so most of these orders find
  // the chunk already taken by a worker, and must not queue it for the other.
  while built.is_empty() {
    builder.order([chunk]);
    // Waiting or being built, never both: one chunk is one piece of work.
    assert!(
      builder.pending() <= 1,
      "{} pieces of work",
      builder.pending()
    );
    built.extend(builder.collect().into_iter().map(|(chunk, _)| chunk));
    orders += 1;
  }

  built.extend(all_of(&builder).into_iter().map(|(chunk, _)| chunk));

  assert!(
    orders > 100,
    "only {orders} orders were given before the mesh came"
  );
  assert_eq!(built, [chunk]);
}

#[test]
fn the_most_wanted_chunk_is_built_first() {
  let (builder, _, _) = builder(1);
  let wanted: Vec<ChunkCoord> = (0..6).map(|cx| ChunkCoord { cx, cy: 12 }).collect();

  builder.order(wanted.clone());

  let built: Vec<ChunkCoord> = all_of(&builder)
    .into_iter()
    .map(|(chunk, _)| chunk)
    .collect();

  // One worker takes them one at a time from the front of the order.
  assert_eq!(built, wanted);
}

#[test]
fn a_chunk_the_map_does_not_have_is_never_ordered() {
  let (builder, grid, _) = builder(2);
  // The first column east of the map's last one: a chunk the map does not have.
  let past_the_east_edge = grid.map_tiles().0 / grid.chunk_tiles();

  assert_eq!(
    grid.index_of(ChunkCoord {
      cx: past_the_east_edge,
      cy: 0
    }),
    None
  );
  builder.order([
    ChunkCoord {
      cx: past_the_east_edge,
      cy: 0,
    },
    ChunkCoord { cx: 1, cy: 1 },
  ]);

  let built = all_of(&builder);

  assert_eq!(built.len(), 1);
  assert_eq!(built[0].0, ChunkCoord { cx: 1, cy: 1 });
}

#[test]
fn a_builder_dropped_with_work_waiting_stops_its_workers() {
  let (builder, _, _) = builder(2);

  builder.order((0..16).flat_map(|cy| (0..16).map(move |cx| ChunkCoord { cx, cy })));
  assert!(builder.pending() > 0);
  // Returning from this test at all is the check: `drop` joins every worker.
  drop(builder);
}
