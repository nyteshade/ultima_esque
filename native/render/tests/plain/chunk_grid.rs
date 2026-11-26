//! How the map is cut into chunks, and which chunks are in view at their nearest copies.

use render::{ChunkCoord, ChunkGrid, RenderError};
use world::Manifest;

use super::meridian::meridian;

/// Chunks in Meridian: 512 tiles over 32-tile chunks is 16 a side.
const MERIDIAN_CHUNKS: u32 = 256;

/// Side of a Meridian chunk, in tiles.
const CHUNK_TILES: f64 = 32.0;

/// Meridian's width and height, in tiles.
const MAP_TILES: f64 = 512.0;

/// Meridian's manifest with one change made to it.
fn changed(change: impl FnOnce(&mut Manifest)) -> Manifest {
  let mut manifest = meridian().manifest.clone();
  change(&mut manifest);

  manifest
}

#[test]
fn meridian_is_cut_into_256_chunks_of_128_quads_a_side() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  assert_eq!(grid.chunk_count(), MERIDIAN_CHUNKS);
  assert_eq!(grid.quads_per_side(), 128);
  assert_eq!(grid.vertices_per_side(), 129);
  assert_eq!(grid.chunks().count(), 256);
  assert_eq!(grid.chunks().next(), Some(ChunkCoord { cx: 0, cy: 0 }));
  assert_eq!(grid.chunks().nth(17), Some(ChunkCoord { cx: 1, cy: 1 }));
  assert_eq!(grid.index_of(ChunkCoord { cx: 1, cy: 1 }), Some(17));
  assert_eq!(grid.index_of(ChunkCoord { cx: 16, cy: 0 }), None);
  assert_eq!(grid.index_of(ChunkCoord { cx: 0, cy: 16 }), None);
}

#[test]
fn the_view_reaches_half_the_map_less_one_chunk() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  assert_eq!(grid.view_tiles().to_bits(), 224.0_f64.to_bits());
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
  let placements = grid.placements(5.0, 7.0, grid.view_tiles());

  assert_eq!(grid.view_tiles().to_bits(), 0.0_f64.to_bits());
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
  let placements = grid.placements(1.0, 510.0, 64.0);
  let find = |cx, cy| {
    placements
      .iter()
      .find(|placement| placement.chunk == ChunkCoord { cx, cy })
      .unwrap()
  };

  // The last column starts at tile 480, which is 33 tiles west of tile 1 through the seam.
  assert_eq!(find(15, 15).east_tiles.to_bits(), (-33.0_f64).to_bits());
  // The first row starts at tile 0, which is 2 tiles south of tile 510 through the seam.
  assert_eq!(find(0, 0).south_tiles.to_bits(), 2.0_f64.to_bits());
  assert_eq!(find(0, 0).east_tiles.to_bits(), (-1.0_f64).to_bits());

  // Neighbours across the seam sit exactly one chunk apart, so the ground is continuous.
  for cy in [14, 15, 0, 1] {
    assert_eq!(
      (find(0, cy).east_tiles - find(15, cy).east_tiles).to_bits(),
      CHUNK_TILES.to_bits()
    );
  }

  for cx in [14, 15, 0, 1] {
    assert_eq!(
      (find(cx, 0).south_tiles - find(cx, 15).south_tiles).to_bits(),
      CHUNK_TILES.to_bits()
    );
  }
}

#[test]
fn a_camera_that_has_flown_laps_round_the_map_sees_the_same_chunks_in_the_same_places() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let view = grid.view_tiles();
  let home = grid.placements(100.5, 300.25, view);

  for laps in [-3.0, 1.0, 40.0] {
    let away = grid.placements(100.5 + laps * MAP_TILES, 300.25 - laps * MAP_TILES, view);

    assert_eq!(home, away, "{laps} laps");
  }

  // 15 of the 16 chunks along each axis are within 224 tiles; the sixteenth is the far copy.
  assert_eq!(home.len(), 15 * 15);
}

#[test]
fn a_focus_that_is_not_a_number_sees_nothing() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  assert!(grid.placements(f64::NAN, 0.0, grid.view_tiles()).is_empty());
  assert!(
    grid
      .placements(0.0, f64::INFINITY, grid.view_tiles())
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
  let map_meters = f64::from(world.manifest.width_tiles) * grid.tile_meters();
  let drawn_to = grid.view_tiles() * grid.tile_meters();

  // The clearest air from the furthest any camera stands: the haze is never complete
  // further off than this. Both distances are shares of the map's width (the haze's 0.4 of
  // it, the ground's half of it less a chunk), so the ground always reaches past the haze
  // on a map whose chunks are a tenth of its width or less. The haze is measured from the
  // eye in every direction (`haze_at` in scene/frame.wgsl) and the ground is drawn to its
  // reach along each of the map's axes, east and south, from the camera's own place: a
  // point the haze has not wholly hidden is nearer the eye than the haze's reach, so it is
  // nearer than that along both axes and from any height, and its chunk is drawn. Toward
  // a corner of the picture and looking down from high up are covered with straight ahead.
  for camera_distance in [0.0, 30.0, 400.0, 5000.0] {
    let fog = rules::fog::Fog::outdoors(camera_distance, 1.0, 0.0, 0.0, map_meters);

    assert!(
      fog.far_meters <= drawn_to,
      "haze complete at {} m, ground drawn to {drawn_to} m",
      fog.far_meters
    );
  }

  assert!(f64::from(world.manifest.chunk_tiles) * grid.tile_meters() <= map_meters / 10.0);
}
