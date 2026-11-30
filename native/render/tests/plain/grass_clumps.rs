//! The two clumps and one copy of them, as the GPU stores them.

use render::{ClumpVertex, CoverInstance, clump_overhang, clump_vertices};
use rules::grass::{
  BLADE_HEIGHT, BLADES, COVER_KINDS, CoverClump, FLOWERS, NUMBERS_PER_CORNER, blade_clump_shape,
  flower_clump_shape,
};

/// Triangles in one blade: a strip of three.
const BLADE_TRIANGLES: usize = 3;

/// Triangles in one flower: a stem and a ring of six petals of two each.
const FLOWER_TRIANGLES: usize = 13;

#[test]
fn each_triangle_of_a_clump_is_sent_once_where_the_rule_gives_it_facing_both_ways() {
  let blades = blade_clump_shape();
  let flowers = flower_clump_shape();
  let (blade_corners, flower_corners) = (clump_vertices(&blades), clump_vertices(&flowers));

  assert_eq!(blade_corners.len(), BLADES as usize * BLADE_TRIANGLES * 3);
  assert_eq!(
    flower_corners.len(),
    FLOWERS as usize * FLOWER_TRIANGLES * 3
  );
  assert_eq!(
    blade_corners.len() * 2,
    blades.positions.len() / NUMBERS_PER_CORNER
  );
  assert_eq!(
    flower_corners.len() * 2,
    flowers.positions.len() / NUMBERS_PER_CORNER
  );
}

#[test]
fn a_clumps_corners_are_the_rules_with_their_lightness() {
  let shape = blade_clump_shape();
  let corners = clump_vertices(&shape);

  // The first triangle of the shape is kept as it is.
  for (corner, at) in corners.iter().take(3).zip(0..) {
    let place = &shape.positions[at * NUMBERS_PER_CORNER..(at + 1) * NUMBERS_PER_CORNER];

    #[expect(
      clippy::cast_possible_truncation,
      reason = "the test narrows as the renderer does"
    )]
    let expected = ClumpVertex {
      position: [place[0] as f32, place[1] as f32, place[2] as f32],
      light: shape.colors[at * NUMBERS_PER_CORNER] as f32,
    };

    assert_eq!(*corner, expected);
  }

  // Roots at the ground, tips no higher than the tallest blade stands.
  assert!(corners.iter().any(|corner| corner.position[1] == 0.0));
  assert!(
    corners
      .iter()
      .all(|corner| (0.0..=BLADE_HEIGHT).contains(&f64::from(corner.position[1])))
  );
}

#[test]
fn a_clump_reaches_further_than_its_own_spread_and_less_than_a_cell() {
  let blades = clump_vertices(&blade_clump_shape());
  let flowers = clump_vertices(&flower_clump_shape());
  let overhang = clump_overhang(&[&blades, &flowers]);
  let spread = blades
    .iter()
    .chain(&flowers)
    .map(|corner| f64::from(corner.position[0]).hypot(f64::from(corner.position[2])))
    .fold(0.0, f64::max);
  let largest = COVER_KINDS
    .iter()
    .map(|kind| kind.scale[0] + kind.scale[1])
    .fold(0.0, f64::max);

  assert!(overhang > spread * largest);
  assert!(overhang < rules::grass::GrassCell::WANTED.width);
  // Either clump alone reaches no further than the two together.
  assert!(clump_overhang(&[&blades]) <= overhang);
  assert!(clump_overhang(&[&flowers]) <= overhang);
}

#[test]
fn a_copy_carries_the_clumps_root_size_tint_turn_rank_and_cell() {
  let clump = CoverClump {
    root: [1.5, 12.25, 6.75],
    turn: std::f64::consts::FRAC_PI_2,
    scale: 1.25,
    tint: [0.25, 0.5, 0.125],
  };
  let copy = CoverInstance::of(&clump, [639.0, 2.0], 0.375);

  assert_eq!(copy.root, [1.5, 12.25, 6.75]);
  assert_eq!(copy.scale, 1.25);
  assert_eq!(copy.tint, [0.25, 0.5, 0.125]);
  assert_eq!(copy.rank, 0.375);
  assert!(copy.turn[0].abs() < 1e-7 && (copy.turn[1] - 1.0).abs() < 1e-7);
  assert_eq!(copy.cell, [639.0, 2.0]);
  // Three vec4s, as the shader reads them.
  assert_eq!(size_of::<CoverInstance>(), 48);
  assert_eq!(size_of::<ClumpVertex>(), 16);
}
