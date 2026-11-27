//! The horizon: the whole map at the coarsest level, drawn beyond the whole chunks.

use render::{ChunkCoord, ChunkGrid, ChunkMesh, DETAIL_STRIDES, HorizonMesh};
use rules::GroundPalette;

use super::meridian::meridian;

/// The chunks a horizon test looks at: the first, one in the middle of the map and the last,
/// whose east and south rims lie on the seams. Found from the grid, so any map size serves.
fn chunks_looked_at(grid: &ChunkGrid) -> [ChunkCoord; 3] {
  let (width, height) = grid.map_tiles();
  let (wide, high) = (width / grid.chunk_tiles(), height / grid.chunk_tiles());

  [
    ChunkCoord { cx: 0, cy: 0 },
    ChunkCoord {
      cx: wide / 2,
      cy: high / 2,
    },
    ChunkCoord {
      cx: wide - 1,
      cy: high - 1,
    },
  ]
}

/// One chunk's part of a horizon built for that chunk alone, with the whole chunk's mesh.
fn part_and_whole(grid: &ChunkGrid, chunk: ChunkCoord) -> (HorizonMesh, ChunkMesh) {
  let world = meridian();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let mut part = HorizonMesh::empty(grid).unwrap();

  part.add_chunk(world, grid, &palette, chunk).unwrap();

  (
    part,
    ChunkMesh::build(world, grid, &palette, chunk).unwrap(),
  )
}

#[test]
fn the_horizon_is_the_coarsest_level_a_chunk_has() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let part = HorizonMesh::empty(&grid).unwrap();
  let cells = grid.quads_per_side() / part.stride;

  assert_eq!(
    HorizonMesh::stride_of(&grid),
    DETAIL_STRIDES.last().copied()
  );
  assert_eq!(part.stride, DETAIL_STRIDES[DETAIL_STRIDES.len() - 1]);
  assert_eq!(part.per_chunk, (cells + 1) * (cells + 1) + 4 * cells);
}

#[test]
fn each_corner_of_the_horizon_is_the_very_vertex_the_whole_chunk_has_there() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let row = grid.vertices_per_side() as usize;
  let cells_of = |part: &HorizonMesh| grid.quads_per_side() as usize / part.stride as usize;
  let mut compared = 0;
  let mut expected = 0;

  for chunk in chunks_looked_at(&grid) {
    let (part, whole) = part_and_whole(&grid, chunk);
    let stride = part.stride as usize;
    let cells = cells_of(&part);

    expected += (cells + 1) * (cells + 1);
    assert_eq!(part.vertices.len(), part.per_chunk as usize);

    for j in 0..=cells {
      for i in 0..=cells {
        assert_eq!(
          part.vertices[j * (cells + 1) + i],
          whole.vertices[j * stride * row + i * stride],
          "{chunk:?} corner {i},{j}"
        );
        compared += 1;
      }
    }
  }

  assert_eq!(compared, expected);
  assert!(compared > 0);
}

#[test]
fn the_skirt_hangs_from_the_rim_by_how_far_the_coarsest_level_strays() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let mut hung = 0;
  let mut expected = 0;

  for chunk in chunks_looked_at(&grid) {
    let (part, whole) = part_and_whole(&grid, chunk);
    let cells = (grid.quads_per_side() / part.stride) as usize;
    let drop = whole.detail_errors_meters[DETAIL_STRIDES.len() - 1];
    let grid_corners = (cells + 1) * (cells + 1);
    let (lowest, highest) = part.spans_meters[0];

    expected += 4 * cells;

    for skirt in &part.vertices[grid_corners..] {
      let corner = part.vertices[..grid_corners]
        .iter()
        .find(|corner| {
          corner.position[0] == skirt.position[0] && corner.position[2] == skirt.position[2]
        })
        .unwrap();
      let on_rim = |at: f32| at == 0.0 || at == part.vertices[grid_corners - 1].position[0];

      assert!(on_rim(skirt.position[0]) || on_rim(skirt.position[2]));
      assert_eq!(skirt.position[1], corner.position[1] - drop, "{chunk:?}");
      assert_eq!((skirt.normal, skirt.color), (corner.normal, corner.color));
      assert!(lowest <= skirt.position[1] && skirt.position[1] <= highest);
      hung += 1;
    }
  }

  assert_eq!(hung, expected);
  assert!(hung > 0);
}

#[test]
fn the_horizon_faces_up_and_its_skirt_faces_out_of_the_chunk() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let index = HorizonMesh::index(&grid).unwrap();
  let (part, _) = part_and_whole(&grid, ChunkCoord { cx: 0, cy: 0 });
  let side = part.vertices[(grid.quads_per_side() / part.stride) as usize].position[0];
  let middle = side / 2.0;
  let cells = (grid.quads_per_side() / part.stride) as usize;
  let (mut up, mut out) = (0, 0);

  assert_eq!(index.len() % 3, 0);

  for triangle in index.chunks(3) {
    let [a, b, c] = [0, 1, 2].map(|at| part.vertices[usize::from(triangle[at])].position);
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    // The way the triangle faces: its front is counter-clockwise, as the pipeline keeps.
    let facing = [
      ab[1] * ac[2] - ab[2] * ac[1],
      ab[2] * ac[0] - ab[0] * ac[2],
      ab[0] * ac[1] - ab[1] * ac[0],
    ];

    if facing[1] > 0.0 {
      up += 1;
    } else if facing == [0.0; 3] {
      // A strip of skirt where the coarsest level strays nowhere has no height.
      out += 1;
    } else {
      // Facing level and away from the chunk's middle.
      let away = [(a[0] + b[0]) / 2.0 - middle, (a[2] + b[2]) / 2.0 - middle];

      assert!(facing[1].abs() < 1e-3 * facing[0].abs().max(facing[2].abs()));
      assert!(
        facing[0] * away[0] + facing[2] * away[1] > 0.0,
        "{triangle:?}"
      );
      out += 1;
    }
  }

  assert_eq!(up, cells * cells * 2);
  assert_eq!(out, 4 * cells * 2);
}

#[test]
fn the_whole_maps_horizon_holds_every_chunk_in_order_in_a_few_megabytes() {
  let world = meridian();
  let grid = ChunkGrid::new(&world.manifest).unwrap();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let horizon = HorizonMesh::build(world, &grid, &palette).unwrap();
  let last = chunks_looked_at(&grid)[2];
  let (part, _) = part_and_whole(&grid, last);
  let per_chunk = horizon.per_chunk as usize;
  let bytes = std::mem::size_of_val(horizon.vertices.as_slice());

  assert_eq!(
    horizon.vertices.len(),
    grid.chunk_count() as usize * per_chunk
  );
  assert_eq!(horizon.spans_meters.len(), grid.chunk_count() as usize);
  assert_eq!(
    &horizon.vertices[horizon.vertices.len() - per_chunk..],
    &part.vertices[..]
  );
  // A whole chunk is 129 by 129 vertices; the horizon is under a fortieth of that a chunk.
  assert!(per_chunk * 40 < (grid.vertices_per_side() * grid.vertices_per_side()) as usize);
  assert!(bytes < 32_000_000, "{bytes} bytes");
}
