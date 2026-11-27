//! The chunk mesh: its size, its heights against the world sampler, and its seams.

use render::{ChunkCoord, ChunkGrid, ChunkMesh, RenderError, chunk_index, narrow};
use rules::GroundPalette;
use world::{World, WorldSampler};

use super::meridian::meridian;

/// Vertices in one Meridian chunk: 129 a side.
const CHUNK_VERTICES: usize = 129 * 129;

/// Vertices along one side of a Meridian chunk.
const SIDE: usize = 129;

/// How far a normal's length may be from 1. Its three parts are each rounded to `f32`, whose
/// spacing just below 1 is 6e-8, so the length is within a few of those; 1e-6 allows for that
/// and is far below any error in the formula, which would be of the order of 1.
const UNIT_TOLERANCE: f32 = 1e-6;

/// The three places the phase 1 screenshots are taken, as tile coordinates: a coast, the
/// mountains and farmland. Same values as in the README's native section.
const SCREENSHOT_PLACES: [(u32, u32); 3] = [(213, 199), (504, 40), (420, 365)];

/// Chunks across the map and down it, from the grid the manifest gives.
fn chunks_across(grid: &ChunkGrid) -> (u32, u32) {
  let (width, height) = grid.map_tiles();

  (width / grid.chunk_tiles(), height / grid.chunk_tiles())
}

/// The chunk that holds the world's highest ground: among the steepest on the map, whatever
/// the map's shape.
fn highest_chunk(world: &World, grid: &ChunkGrid) -> ChunkCoord {
  let width = usize::try_from(world.manifest.vertex_width).unwrap();
  let highest = (0..world.heights.len())
    .max_by(|a, b| world.heights[*a].total_cmp(&world.heights[*b]))
    .unwrap();
  let vertices_per_chunk = usize::try_from(grid.quads_per_side()).unwrap();

  ChunkCoord {
    cx: u32::try_from(highest % width / vertices_per_chunk).unwrap(),
    cy: u32::try_from(highest / width / vertices_per_chunk).unwrap(),
  }
}

/// The four edges of a chunk's mesh, each as height, normal and colour per vertex.
struct Edges {
  /// The row along the chunk's north side, west to east.
  north: Vec<[f32; 7]>,
  /// The row along the chunk's south side, west to east.
  south: Vec<[f32; 7]>,
  /// The column along the chunk's west side, north to south.
  west: Vec<[f32; 7]>,
  /// The column along the chunk's east side, north to south.
  east: Vec<[f32; 7]>,
}

/// What must agree where two chunks meet: a vertex's height, normal and colour.
fn surface(mesh: &ChunkMesh, row: usize, column: usize) -> [f32; 7] {
  let vertex = &mesh.vertices[row * SIDE + column];
  let [nx, ny, nz] = vertex.normal;
  let [r, g, b] = vertex.color;

  [vertex.position[1], nx, ny, nz, r, g, b]
}

/// The four edges of a mesh.
fn edges(mesh: &ChunkMesh) -> Edges {
  Edges {
    north: (0..SIDE).map(|column| surface(mesh, 0, column)).collect(),
    south: (0..SIDE)
      .map(|column| surface(mesh, SIDE - 1, column))
      .collect(),
    west: (0..SIDE).map(|row| surface(mesh, row, 0)).collect(),
    east: (0..SIDE).map(|row| surface(mesh, row, SIDE - 1)).collect(),
  }
}

/// Requires every vertex of a mesh to sit at the height the world sampler gives for its place,
/// and returns how many vertices were compared.
fn heights_agree(
  mesh: &ChunkMesh,
  sampler: &WorldSampler<'_>,
  world: &World,
  chunk: ChunkCoord,
) -> usize {
  let manifest = &world.manifest;
  let step = 1.0 / f64::from(manifest.vertices_per_tile);
  let mut compared = 0;

  for (j, row) in (0u32..).zip(mesh.vertices.chunks(SIDE)) {
    for (i, vertex) in (0u32..).zip(row) {
      let tx = f64::from(chunk.cx * manifest.chunk_tiles) + f64::from(i) * step;
      let ty = f64::from(chunk.cy * manifest.chunk_tiles) + f64::from(j) * step;
      let expected = narrow(sampler.height_at(tx, ty) * manifest.tile_size_meters);

      assert_eq!(
        vertex.position[1].to_bits(),
        expected.to_bits(),
        "chunk {chunk:?} vertex {i},{j}"
      );
      compared += 1;
    }
  }

  compared
}

#[test]
fn a_chunk_has_129_vertices_a_side_and_two_triangles_per_quad() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let mesh = ChunkMesh::build(world, &grid, &palette, ChunkCoord { cx: 3, cy: 5 }).unwrap();
  let index = chunk_index(&grid).unwrap();

  assert_eq!(mesh.vertices.len(), CHUNK_VERTICES);
  assert_eq!(index.len(), 128 * 128 * 6);
  assert!(
    index
      .iter()
      .all(|vertex| usize::from(*vertex) < CHUNK_VERTICES)
  );
  assert_eq!(index[..6], [0, 129, 1, 1, 129, 130]);
  assert_eq!(index[index.len() - 1], 16640);
}

#[test]
fn positions_are_meters_from_the_chunks_corner_on_a_regular_grid() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let mesh = ChunkMesh::build(world, &grid, &palette, ChunkCoord { cx: 0, cy: 0 }).unwrap();
  let last = &mesh.vertices[CHUNK_VERTICES - 1];

  // 10 m tiles of 4 vertices: 2.5 m between vertices, 320 m across a chunk.
  assert_eq!(mesh.vertices[0].position[0].to_bits(), 0.0_f32.to_bits());
  assert_eq!(mesh.vertices[1].position[0].to_bits(), 2.5_f32.to_bits());
  assert_eq!(mesh.vertices[SIDE].position[2].to_bits(), 2.5_f32.to_bits());
  assert_eq!(last.position[0].to_bits(), 320.0_f32.to_bits());
  assert_eq!(last.position[2].to_bits(), 320.0_f32.to_bits());
}

#[test]
fn every_triangle_faces_up_and_every_normal_is_a_unit_vector_pointing_up() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  // The mountains: the chunk with the highest ground on the map.
  let mesh = ChunkMesh::build(world, &grid, &palette, highest_chunk(world, &grid)).unwrap();
  let index = chunk_index(&grid).unwrap();

  for triangle in index.chunks(3) {
    let [a, b, c] = [triangle[0], triangle[1], triangle[2]]
      .map(|vertex| mesh.vertices[usize::from(vertex)].position);
    let (ux, uz) = (b[0] - a[0], b[2] - a[2]);
    let (vx, vz) = (c[0] - a[0], c[2] - a[2]);

    // The vertical part of (b - a) x (c - a): above zero for a triangle wound
    // counter-clockwise seen from above, whatever its heights.
    assert!(uz * vx - ux * vz > 0.0, "triangle {triangle:?}");
  }

  for vertex in &mesh.vertices {
    let [x, y, z] = vertex.normal;

    assert!(((x * x + y * y + z * z).sqrt() - 1.0).abs() < UNIT_TOLERANCE);
    assert!(y > 0.0);
  }

  assert!(mesh.lowest_meters < mesh.highest_meters);
  assert!(
    mesh
      .vertices
      .iter()
      .all(|vertex| (mesh.lowest_meters..=mesh.highest_meters).contains(&vertex.position[1]))
  );
}

#[test]
fn mesh_heights_equal_the_world_samplers_at_the_three_screenshot_places() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let sampler = WorldSampler::new(world).unwrap();
  let (wide, high) = chunks_across(&grid);
  let mut compared = 0;

  for (tx, ty) in SCREENSHOT_PLACES {
    let home = ChunkCoord {
      cx: tx / world.manifest.chunk_tiles,
      cy: ty / world.manifest.chunk_tiles,
    };

    // The chunk the camera is over and the eight round it.
    for (dx, dy) in [
      (0, 0),
      (1, 0),
      (2, 0),
      (0, 1),
      (1, 1),
      (2, 1),
      (0, 2),
      (1, 2),
      (2, 2),
    ] {
      let chunk = ChunkCoord {
        cx: (home.cx + wide + dx - 1) % wide,
        cy: (home.cy + high + dy - 1) % high,
      };
      let mesh = ChunkMesh::build(world, &grid, &palette, chunk).unwrap();

      compared += heights_agree(&mesh, &sampler, world, chunk);
    }
  }

  assert_eq!(compared, 3 * 9 * CHUNK_VERTICES);
}

#[test]
fn over_the_whole_map_heights_equal_the_samplers_and_every_seam_is_closed() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let sampler = WorldSampler::new(world).unwrap();
  let (wide, high) = chunks_across(&grid);
  let chunks = usize::try_from(grid.chunk_count()).unwrap();
  let mut compared = 0;
  let mut seams = 0;
  let all: Vec<Edges> = grid
    .chunks()
    .map(|chunk| {
      let mesh = ChunkMesh::build(world, &grid, &palette, chunk).unwrap();

      compared += heights_agree(&mesh, &sampler, world, chunk);

      edges(&mesh)
    })
    .collect();

  for chunk in grid.chunks() {
    let here = &all[grid.index_of(chunk).unwrap()];
    // The neighbour to the east and to the south, round the wrap seam for the last column
    // and the last row.
    let east = &all[grid
      .index_of(ChunkCoord {
        cx: (chunk.cx + 1) % wide,
        cy: chunk.cy,
      })
      .unwrap()];
    let south = &all[grid
      .index_of(ChunkCoord {
        cx: chunk.cx,
        cy: (chunk.cy + 1) % high,
      })
      .unwrap()];

    assert_eq!(here.east, east.west, "east seam of {chunk:?}");
    assert_eq!(here.south, south.north, "south seam of {chunk:?}");
    seams += 2;
  }

  assert_eq!(chunks, usize::try_from(wide * high).unwrap());
  assert_eq!(compared, chunks * CHUNK_VERTICES);
  assert_eq!(seams, 2 * chunks);
}

#[test]
fn a_world_whose_heights_stop_short_is_refused_naming_the_missing_position() {
  let mut world = meridian().clone();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();

  world.heights.truncate(1000);

  let error = ChunkMesh::build(&world, &grid, &palette, ChunkCoord { cx: 0, cy: 0 }).unwrap_err();

  assert!(
    matches!(
      error,
      RenderError::OutsideWorld {
        what: "height",
        available: 1000,
        ..
      }
    ),
    "{error}"
  );
}
