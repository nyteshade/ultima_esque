//! How the map is cut into chunks, and which chunks are in view at their nearest copies.

use render::{ChunkCoord, ChunkGrid, GroundReach, RenderError};
use rules::CameraRig;
use world::Manifest;

use super::meridian::meridian;

/// Chunks across Meridian, west to east, as its manifest gives them.
fn chunks_wide() -> u32 {
  let manifest = &meridian().manifest;

  manifest.width_tiles / manifest.chunk_tiles
}

/// Chunks down Meridian, north to south.
fn chunks_high() -> u32 {
  let manifest = &meridian().manifest;

  manifest.height_tiles / manifest.chunk_tiles
}

/// Side of a Meridian chunk, in tiles.
fn chunk_tiles() -> f64 {
  f64::from(meridian().manifest.chunk_tiles)
}

/// Meridian's width, in tiles.
fn map_tiles() -> f64 {
  f64::from(meridian().manifest.width_tiles)
}

/// Meridian's manifest with one change made to it.
fn changed(change: impl FnOnce(&mut Manifest)) -> Manifest {
  let mut manifest = meridian().manifest.clone();
  change(&mut manifest);

  manifest
}

#[test]
fn meridian_is_cut_into_whole_chunks_of_its_chunk_tiles_times_its_vertices_a_tile() {
  let manifest = &meridian().manifest;
  let grid = ChunkGrid::new(manifest).unwrap();
  let (wide, high) = (chunks_wide(), chunks_high());
  let quads = manifest.chunk_tiles * manifest.vertices_per_tile;
  // The second row's second chunk comes one row and one chunk after the first.
  let second = usize::try_from(wide + 1).unwrap();

  assert_eq!(wide * manifest.chunk_tiles, manifest.width_tiles);
  assert_eq!(high * manifest.chunk_tiles, manifest.height_tiles);
  assert_eq!(grid.chunk_count(), wide * high);
  assert_eq!(grid.quads_per_side(), quads);
  assert_eq!(grid.vertices_per_side(), quads + 1);
  assert_eq!(grid.chunks().count(), (wide * high) as usize);
  assert_eq!(grid.chunks().next(), Some(ChunkCoord { cx: 0, cy: 0 }));
  assert_eq!(grid.chunks().nth(second), Some(ChunkCoord { cx: 1, cy: 1 }));
  assert_eq!(grid.index_of(ChunkCoord { cx: 1, cy: 1 }), Some(second));
  assert_eq!(grid.index_of(ChunkCoord { cx: wide, cy: 0 }), None);
  assert_eq!(grid.index_of(ChunkCoord { cx: 0, cy: high }), None);
}

#[test]
fn a_chunk_is_drawn_no_further_than_half_the_map_less_one_chunk() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  assert_eq!(
    grid.copy_reach_tiles().to_bits(),
    (map_tiles() / 2.0 - chunk_tiles()).to_bits()
  );
}

#[test]
fn a_map_too_small_to_have_a_far_copy_draws_only_the_chunk_under_the_camera() {
  let grid = ChunkGrid::new(&changed(|manifest| {
    manifest.width_tiles = 32;
    manifest.height_tiles = 32;
    manifest.vertex_width = 128;
    manifest.vertex_height = 128;
  }))
  .unwrap();
  let placements = grid.placements(5.0, 7.0, grid.copy_reach_tiles());

  assert_eq!(grid.copy_reach_tiles().to_bits(), 0.0_f64.to_bits());
  assert_eq!(placements.len(), 1);
  assert_eq!(placements[0].east_tiles.to_bits(), (-5.0_f64).to_bits());
  assert_eq!(placements[0].south_tiles.to_bits(), (-7.0_f64).to_bits());
}

#[test]
fn chunks_in_view_come_nearest_first_and_each_only_once() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let placements = grid.placements(250.0, 130.0, 100.0);
  let mut seen: Vec<ChunkCoord> = Vec::new();

  // Chunk centres within 116 tiles of the focus on both axes: columns 4 to 10 and rows 0 to 7.
  assert_eq!(placements.len(), 7 * 8);
  assert!(
    placements[0].reach_tiles < 0.0,
    "the camera's own chunk is first"
  );
  assert_eq!(placements[0].chunk, ChunkCoord { cx: 7, cy: 4 });

  for pair in placements.windows(2) {
    assert!(pair[0].reach_tiles <= pair[1].reach_tiles);
  }

  for placement in &placements {
    assert!(placement.reach_tiles < 100.0);
    assert!(
      !seen.contains(&placement.chunk),
      "{:?} twice",
      placement.chunk
    );
    seen.push(placement.chunk);
  }
}

#[test]
fn a_chunk_is_placed_at_its_own_tiles_when_the_seam_is_far_away() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let placements = grid.placements(250.0, 130.0, 100.0);
  let placement = placements
    .iter()
    .find(|placement| placement.chunk == ChunkCoord { cx: 9, cy: 2 })
    .unwrap();

  // Chunk 9,2 starts at tile 288,64: 38 tiles east and 66 tiles north of the focus.
  assert_eq!(placement.east_tiles.to_bits(), 38.0_f64.to_bits());
  assert_eq!(placement.south_tiles.to_bits(), (-66.0_f64).to_bits());
}

#[test]
fn near_an_edge_the_far_side_of_the_map_is_placed_across_the_seam() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let (east_last, south_last) = (chunks_wide() - 1, chunks_high() - 1);
  // Two tiles short of the map's south edge, one tile in from its west edge.
  let focus_y = f64::from(meridian().manifest.height_tiles) - 2.0;
  let placements = grid.placements(1.0, focus_y, 2.0 * chunk_tiles());
  let find = |cx, cy| {
    placements
      .iter()
      .find(|placement| placement.chunk == ChunkCoord { cx, cy })
      .unwrap()
  };

  // The last column starts a chunk short of the map's width, which is a chunk and a tile
  // west of tile 1 through the seam.
  assert_eq!(
    find(east_last, south_last).east_tiles.to_bits(),
    (-chunk_tiles() - 1.0).to_bits()
  );
  // The first row starts at tile 0, which is 2 tiles south of the focus through the seam.
  assert_eq!(find(0, 0).south_tiles.to_bits(), 2.0_f64.to_bits());
  assert_eq!(find(0, 0).east_tiles.to_bits(), (-1.0_f64).to_bits());

  // Neighbours across the seam sit exactly one chunk apart, so the ground is continuous.
  for cy in [south_last - 1, south_last, 0, 1] {
    assert_eq!(
      (find(0, cy).east_tiles - find(east_last, cy).east_tiles).to_bits(),
      chunk_tiles().to_bits()
    );
  }

  for cx in [east_last - 1, east_last, 0, 1] {
    assert_eq!(
      (find(cx, 0).south_tiles - find(cx, south_last).south_tiles).to_bits(),
      chunk_tiles().to_bits()
    );
  }
}

#[test]
fn a_camera_that_has_flown_laps_round_the_map_sees_the_same_chunks_in_the_same_places() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let view = grid.copy_reach_tiles();
  let home = grid.placements(100.5, 300.25, view);

  for laps in [-3.0, 1.0, 40.0] {
    let away = grid.placements(
      100.5 + laps * map_tiles(),
      300.25 - laps * map_tiles(),
      view,
    );

    assert_eq!(home, away, "{laps} laps");
  }

  // All but one of the chunks along each axis are within half the map less a chunk; the
  // last is the far copy.
  assert_eq!(
    home.len(),
    ((chunks_wide() - 1) * (chunks_high() - 1)) as usize
  );
}

#[test]
fn a_focus_that_is_not_a_number_sees_nothing() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  assert!(
    grid
      .placements(f64::NAN, 0.0, grid.copy_reach_tiles())
      .is_empty()
  );
  assert!(
    grid
      .placements(0.0, f64::INFINITY, grid.copy_reach_tiles())
      .is_empty()
  );
}

#[test]
fn worlds_this_renderer_cannot_draw_are_refused_by_name() {
  let refused: [(&str, Manifest); 6] = [
    ("wrap", changed(|manifest| manifest.wrap.x = false)),
    ("chunkTiles", changed(|manifest| manifest.chunk_tiles = 0)),
    ("chunkTiles", changed(|manifest| manifest.chunk_tiles = 30)),
    (
      "vertices along a chunk's side",
      changed(|manifest| manifest.chunk_tiles = 64),
    ),
    (
      "vertex grid",
      changed(|manifest| manifest.vertex_height = 1024),
    ),
    (
      "tileSizeMeters",
      changed(|manifest| manifest.tile_size_meters = 0.0),
    ),
  ];
  let mut checked = 0;

  for (expected, manifest) in refused {
    let error = ChunkGrid::new(&manifest).unwrap_err();

    assert!(
      matches!(&error, RenderError::UnsupportedWorld { what, .. } if *what == expected),
      "expected {expected}, got {error}"
    );
    checked += 1;
  }

  assert_eq!(checked, 6);
}

#[test]
fn the_haze_is_complete_before_the_ground_ends_so_nothing_appears_at_a_hard_edge() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let reach = GroundReach::of(&world.manifest, &grid);
  let map_meters = f64::from(world.manifest.width_tiles) * grid.tile_meters();
  let mut checked = 0;

  // The clearest air from cameras from the nearest to further than any camera stands: the
  // ground is drawn as far as the haze leaves anything in sight, from whole chunks or from
  // the horizon. The haze is measured from the eye in every direction (`haze_at` in
  // scene/frame.wgsl) and the ground is drawn to its reach along each of the map's axes,
  // east and south, from the camera's own place: a point the haze has not wholly hidden is
  // nearer the eye than the haze's reach, so it is nearer than that along both axes and
  // from any height, and its chunk is drawn. Toward a corner of the picture and looking
  // down from high up are covered with straight ahead.
  for camera_distance in [0.0, 30.0, 400.0, 5000.0] {
    let fog = rules::fog::Fog::outdoors(camera_distance, 1.0, 0.0, 0.0, map_meters);
    let (whole, horizon) = reach.this_frame(fog.far_meters);

    assert_eq!(
      horizon.to_bits(),
      fog.far_meters.to_bits(),
      "haze complete at {} m, ground drawn to {horizon} m",
      fog.far_meters
    );
    assert!(whole <= horizon && whole <= reach.whole_meters());
    checked += 1;
  }

  assert_eq!(checked, 4);
  // The haze's furthest is a share of the map short of where the nearest copy of a chunk
  // stops being the one to draw, on a map whose chunks are a tenth of its width or less.
  assert!(f64::from(world.manifest.chunk_tiles) * grid.tile_meters() <= map_meters / 10.0);
  assert!(
    rules::fog::Fog::outdoors(f64::INFINITY, 1.0, 0.0, 0.0, map_meters).far_meters
      <= reach.farthest_meters()
  );
}

#[test]
fn whole_chunks_reach_as_far_as_the_haze_lets_the_widest_zoom_see_in_a_square_picture() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let reach = GroundReach::of(&world.manifest, &grid);
  let map_meters = f64::from(world.manifest.width_tiles) * grid.tile_meters();
  let sight = |aspect: f64| {
    rules::fog::Fog::outdoors(
      CameraRig::widest_distance(&world.manifest, aspect),
      1.0,
      0.0,
      0.0,
      map_meters,
    )
    .far_meters
  };

  assert_eq!(reach.whole_meters().to_bits(), sight(1.0).to_bits());

  // A screen is wider than it is tall, so its widest zoom stands nearer and its haze ends
  // within the whole chunks: the horizon draws nothing there in the clearest air.
  for aspect in [16.0 / 10.0, 16.0 / 9.0, 3456.0 / 2234.0] {
    let (whole, horizon) = reach.this_frame(sight(aspect));

    assert_eq!(whole.to_bits(), horizon.to_bits(), "{aspect}");
  }

  // A picture taller than wide sees past the whole chunks, and the horizon draws the rest.
  let (whole, horizon) = reach.this_frame(sight(0.5));

  assert_eq!(whole.to_bits(), reach.whole_meters().to_bits());
  assert!(horizon > whole);
  // Far less than the half of the map less a chunk the ground was once drawn to.
  assert!(reach.chunk_budget(&grid) < grid.most_in_view(grid.copy_reach_tiles()) / 4);
}
