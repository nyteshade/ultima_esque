//! The coarser triangle lists of a chunk: no gaps, the same rim at every level.

use std::collections::BTreeSet;

use render::{
  COARSER_LEVELS, ChunkGrid, DETAIL_STRIDES, chunk_index, detail_error, detail_index,
  has_detail_level,
};

use super::meridian::meridian;

/// Where vertex `index` of a chunk with `row` vertices a side is, in vertices east and south.
fn at(index: u16, row: u32) -> (i64, i64) {
  let index = u32::from(index);

  (i64::from(index % row), i64::from(index / row))
}

/// Twice the area of each triangle of `list` seen from above, signed by its winding.
fn doubled_areas(list: &[u16], row: u32) -> Vec<i64> {
  list
    .as_chunks::<3>()
    .0
    .iter()
    .map(|corners| {
      let [a, b, c] = [
        at(corners[0], row),
        at(corners[1], row),
        at(corners[2], row),
      ];

      (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    })
    .collect()
}

/// The sides of the triangles of `list` that lie along the chunk's rim, each as its two
/// vertex numbers, the lower first.
fn rim_sides(list: &[u16], row: u32) -> BTreeSet<(u16, u16)> {
  let last = i64::from(row) - 1;
  let on_rim = |a: (i64, i64), b: (i64, i64)| {
    (a.0 == b.0 && (a.0 == 0 || a.0 == last)) || (a.1 == b.1 && (a.1 == 0 || a.1 == last))
  };

  list
    .as_chunks::<3>()
    .0
    .iter()
    .flat_map(|corners| {
      [
        (corners[0], corners[1]),
        (corners[1], corners[2]),
        (corners[2], corners[0]),
      ]
    })
    .filter(|(a, b)| on_rim(at(*a, row), at(*b, row)))
    .map(|(a, b)| (a.min(b), a.max(b)))
    .collect()
}

#[test]
fn every_level_covers_the_whole_chunk_once_wound_as_the_finest_is() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let (side, row) = (grid.quads_per_side(), grid.vertices_per_side());
  let finest = chunk_index(&grid).unwrap();
  let winding = doubled_areas(&finest, row)[0].signum();

  assert_eq!(COARSER_LEVELS, 3);

  for stride in DETAIL_STRIDES {
    assert!(has_detail_level(&grid, stride));

    let list = detail_index(&grid, stride).unwrap();
    let areas = doubled_areas(&list, row);

    // No triangle is flat or turned over, and together they cover the chunk exactly: with
    // none turned over, that leaves no gap and no overlap.
    assert!(
      areas.iter().all(|area| area.signum() == winding),
      "{stride}"
    );
    assert_eq!(
      areas.iter().sum::<i64>().abs(),
      2 * i64::from(side) * i64::from(side),
      "{stride}"
    );
    // Far fewer triangles: under a third at each step once the rim is counted.
    assert!(list.len() < finest.len() / 3, "{stride}: {}", list.len());
  }

  let counts: Vec<usize> = DETAIL_STRIDES
    .iter()
    .map(|stride| detail_index(&grid, *stride).unwrap().len() / 3)
    .collect();

  assert!(counts[0] > counts[1] && counts[1] > counts[2], "{counts:?}");
}

#[test]
fn the_rim_of_a_chunk_is_the_same_line_at_every_level_so_neighbours_meet_without_a_gap() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let row = grid.vertices_per_side();
  let finest = rim_sides(&chunk_index(&grid).unwrap(), row);

  // Every quad's side along the rim: four sides of `quads_per_side` each.
  assert_eq!(finest.len(), 4 * grid.quads_per_side() as usize);

  for stride in DETAIL_STRIDES {
    // The very same sides between the very same vertices: the heights along a shared edge
    // are those of the same vertices whatever level either neighbour is drawn with.
    assert_eq!(
      rim_sides(&detail_index(&grid, stride).unwrap(), row),
      finest,
      "{stride}"
    );
  }
}

#[test]
fn inside_the_rim_a_coarser_level_uses_only_every_so_many_vertices() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();
  let row = grid.vertices_per_side();
  let last = i64::from(row) - 1;

  for stride in DETAIL_STRIDES {
    let step = i64::from(stride);

    for index in detail_index(&grid, stride).unwrap() {
      let (x, y) = at(index, row);
      let on_rim = x == 0 || y == 0 || x == last || y == last;

      assert!(
        on_rim || (x % step == 0 && y % step == 0),
        "{stride}: {x},{y}"
      );
    }
  }
}

#[test]
fn a_stride_that_does_not_fit_the_chunk_is_refused() {
  let grid = ChunkGrid::new(&meridian().manifest).unwrap();

  for stride in [0, 1, 3, grid.quads_per_side()] {
    assert!(!has_detail_level(&grid, stride), "{stride}");
    assert!(detail_index(&grid, stride).is_err(), "{stride}");
  }
}

#[test]
fn a_level_s_error_is_how_far_its_triangles_are_from_the_heights_it_leaves_out() {
  // A chunk of four quads a side. Flat, and a plane that tilts: no level gets either wrong.
  let flat = vec![3.0_f32; 25];
  let tilted: Vec<f32> = (0..25_u8)
    .map(|i| f32::from(i % 5) * 0.5 + f32::from(i / 5))
    .collect();

  assert_eq!(detail_error(&flat, 5, 2).to_bits(), 0.0_f32.to_bits());
  assert!(detail_error(&tilted, 5, 2) < 1e-6 && detail_error(&tilted, 5, 4) < 1e-6);

  // One vertex raised 2 m that every coarser level leaves out.
  let mut bump = flat.clone();

  bump[5 + 1] = 5.0;
  assert!((detail_error(&bump, 5, 2) - 2.0).abs() < 1e-6);
  assert!((detail_error(&bump, 5, 4) - 2.0).abs() < 1e-6);

  // A vertex raised 1 m that the first coarser level keeps and the second leaves out. The
  // first is wrong by half of it, at the vertices between that one and its neighbours.
  let mut kept = flat.clone();

  kept[2 * 5 + 2] = 4.0;
  assert!((detail_error(&kept, 5, 2) - 0.5).abs() < 1e-6);
  assert!((detail_error(&kept, 5, 4) - 1.0).abs() < 1e-6);
  // A stride that does not fit measures nothing.
  assert_eq!(detail_error(&bump, 5, 3).to_bits(), 0.0_f32.to_bits());
}
