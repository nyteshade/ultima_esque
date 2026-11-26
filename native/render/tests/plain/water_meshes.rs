//! The three meshes the water is drawn from: the surface's grid, a ring and a bubble.

use render::{BubbleMesh, RingMesh, WaterMesh};
use rules::water_surface::{WATER_CELLS, WaterGrid};
use rules::{RING_BAND, RING_SIDES};

/// How far Meridian runs before it wraps, in meters: 512 tiles of 10 m.
const MERIDIAN_METERS: f64 = 5120.0;

/// How far a single-precision corner may be from the double it was narrowed from, as a
/// share of its size.
const NARROWING: f64 = 1e-6;

/// Twice the area of a flat triangle of corners given as east and south, signed: negative
/// when the corners run counter-clockwise seen from above, where south is toward the
/// viewer's feet.
fn signed_area(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f64 {
  let [ax, az] = a.map(f64::from);
  let [bx, bz] = b.map(f64::from);
  let [cx, cz] = c.map(f64::from);

  (bx - ax) * (cz - az) - (bz - az) * (cx - ax)
}

#[test]
fn the_surface_is_a_level_grid_centred_on_its_middle_with_every_triangle_facing_up() {
  let grid = WaterGrid::of(MERIDIAN_METERS, MERIDIAN_METERS);
  let mesh = WaterMesh::build(&grid).unwrap();
  let row = (WATER_CELLS + 1) as usize;
  let half = f64::from(WATER_CELLS) / 2.0 * grid.across;

  assert_eq!(mesh.corners.len(), row * row);
  assert_eq!(mesh.indices.len(), (WATER_CELLS * WATER_CELLS * 6) as usize);

  // From the north-west corner to the south-east, with the middle at the origin.
  let [west, north] = mesh.corners[0].map(f64::from);
  let [east, south] = mesh.corners[row * row - 1].map(f64::from);
  let [middle_east, middle_south] = mesh.corners[row * row / 2].map(f64::from);

  assert!((west + half).abs() < half * NARROWING && (north + half).abs() < half * NARROWING);
  assert!((east - half).abs() < half * NARROWING && (south - half).abs() < half * NARROWING);
  assert_eq!((middle_east, middle_south), (0.0, 0.0));

  // Neighbours along a row are one cell apart.
  let step = f64::from(mesh.corners[1][0]) - f64::from(mesh.corners[0][0]);

  assert!((step - grid.across).abs() < half * NARROWING);

  let mut area = 0.0;

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let [a, b, c] = [0, 1, 2].map(|corner| mesh.corners[triangle[corner] as usize]);
    let doubled = signed_area(a, b, c);

    // Counter-clockwise seen from above, as the ground's triangles are.
    assert!(doubled < 0.0, "{triangle:?}");
    area -= doubled / 2.0;
  }

  // The triangles cover the whole grid once.
  let whole = (2.0 * half) * (2.0 * half);

  assert!(
    (area - whole).abs() < whole * NARROWING,
    "{area} of {whole}"
  );
}

#[test]
fn a_grid_with_more_corners_than_sixteen_bits_can_name_is_refused() {
  let mut grid = WaterGrid::of(MERIDIAN_METERS, MERIDIAN_METERS);

  grid.cells = 255;
  assert_eq!(WaterMesh::build(&grid).unwrap().corners.len(), 256 * 256);

  grid.cells = 256;

  let error = WaterMesh::build(&grid).unwrap_err().to_string();

  assert!(
    error.contains("256") && error.contains("at most 255"),
    "{error}"
  );

  // A count large enough to overflow the arithmetic is refused the same way.
  grid.cells = u32::MAX;
  assert!(WaterMesh::build(&grid).is_err());
}

#[test]
fn a_ring_is_a_band_from_its_inner_edge_to_a_radius_of_one() {
  let mesh = RingMesh::build(RING_BAND, RING_SIDES);
  let sides = RING_SIDES as usize;

  assert_eq!(mesh.corners.len(), sides * 2);
  assert_eq!(mesh.indices.len(), sides * 6);

  for (place, corner) in mesh.corners.iter().enumerate() {
    let radius = f64::from(corner[0]).hypot(f64::from(corner[1]));
    let expected = if place % 2 == 0 { RING_BAND } else { 1.0 };

    assert!(
      (radius - expected).abs() < NARROWING,
      "corner {place}: {radius}"
    );
  }

  // Every triangle has some area, and together they cover the band: the area between two
  // regular polygons of that many sides.
  let mut area = 0.0;

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let [a, b, c] = [0, 1, 2].map(|corner| mesh.corners[triangle[corner] as usize]);
    let doubled = signed_area(a, b, c).abs();

    assert!(doubled > 0.0, "{triangle:?}");
    area += doubled / 2.0;
  }

  let turn = std::f64::consts::TAU / f64::from(RING_SIDES);
  let polygon = f64::from(RING_SIDES) / 2.0 * turn.sin();
  let band = polygon * (1.0 - RING_BAND * RING_BAND);

  assert!((area - band).abs() < band * 1e-5, "{area} of {band}");
}

#[test]
fn a_ring_of_too_few_or_too_many_sides_is_no_ring() {
  for sides in [0, 1, 2, 40_000, u32::MAX] {
    let mesh = RingMesh::build(RING_BAND, sides);

    assert!(
      mesh.corners.is_empty() && mesh.indices.is_empty(),
      "{sides}"
    );
  }

  assert_eq!(RingMesh::build(RING_BAND, 3).indices.len(), 18);
}

#[test]
fn a_bubble_is_a_ball_of_radius_one_with_eight_faces_round_and_six_down() {
  let mesh = BubbleMesh::build();

  // Seven rings of nine corners: the seam's corners are doubled, as three.js doubles them.
  assert_eq!(mesh.corners.len(), 7 * 9);
  // Two triangles a face, eight faces round and six down.
  assert_eq!(mesh.indices.len(), 8 * 6 * 2 * 3);

  for corner in &mesh.corners {
    let radius = corner
      .iter()
      .map(|part| f64::from(*part).powi(2))
      .sum::<f64>()
      .sqrt();

    assert!((radius - 1.0).abs() < NARROWING, "{corner:?}");
  }

  assert!(
    mesh
      .indices
      .iter()
      .all(|corner| (*corner as usize) < mesh.corners.len())
  );
}
