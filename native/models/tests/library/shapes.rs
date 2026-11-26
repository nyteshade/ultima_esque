//! The bare shapes: each is closed, faces out and has the size it was asked for.

use models::{
  Lattice, Station, Vec3, ball, bevel_block, block, capsule, circle_outline, cone, cylinder,
  frustum, lathe, lump, prism, sweep, torus, triangulate, tube,
};

use crate::support::painted;

#[test]
fn every_primitive_is_a_closed_surface_that_faces_out() {
  let ring = circle_outline(0.2, 8);
  let chevron = [
    (-2.0, 0.0),
    (0.0, 1.5),
    (2.0, 0.0),
    (1.7, 0.0),
    (0.0, 1.2),
    (-1.7, 0.0),
  ];
  let path = [
    (Vec3::new(0.0, 0.0, 0.0), 0.3),
    (Vec3::new(0.2, 1.0, 0.0), 0.25),
    (Vec3::new(0.8, 2.0, 0.3), 0.15),
    (Vec3::new(1.6, 2.6, 0.9), 0.0),
  ];
  let shapes = [
    ("block", block(1.0, 2.0, 3.0)),
    ("bevel block", bevel_block(1.0, 2.0, 3.0, 0.05)),
    ("cylinder", cylinder(0.5, 2.0, 12)),
    ("frustum", frustum(0.5, 0.2, 2.0, 12)),
    ("cone", cone(0.5, 2.0, 12)),
    ("upside-down cone", frustum(0.0, 0.5, 2.0, 12)),
    ("capsule", capsule(0.5, 2.0, 12, 4)),
    ("capsule that is a ball", capsule(0.5, 1.0, 12, 4)),
    (
      "well ring",
      lathe(
        &[(1.0, 0.0), (1.2, 0.0), (1.2, 0.9), (1.0, 0.9), (1.0, 0.0)],
        16,
      ),
    ),
    ("ball", ball(1.0, 2)),
    ("lump", lump(1.0, 3, 0.3, 7)),
    ("torus", torus(1.0, 0.1, 16, 6)),
    ("tube", tube(&path, 8)),
    (
      "roof prism",
      prism(
        &chevron,
        Vec3::new(0.0, 3.0, -4.0),
        Vec3::new(0.0, 3.0, 4.0),
        Vec3::Y,
      ),
    ),
    (
      "bent sweep",
      sweep(
        &ring,
        &[
          Station {
            at: Vec3::ZERO,
            scale: 1.0,
          },
          Station {
            at: Vec3::new(0.0, 1.0, 0.0),
            scale: 1.0,
          },
          Station {
            at: Vec3::new(0.5, 1.8, 0.0),
            scale: 0.6,
          },
        ],
        Vec3::Z,
        false,
      ),
    ),
  ];

  for (name, shape) in &shapes {
    let faults = painted(shape).closed_faults();

    assert!(faults.is_empty(), "{name}: {faults:?}");
  }

  assert_eq!(shapes.len(), 15, "primitives checked");
}

#[test]
fn a_block_has_the_size_it_was_asked_for_and_stands_on_the_ground() {
  let bounds = painted(&block(1.0, 2.0, 3.0))
    .bounds()
    .expect("a block has corners");

  assert_eq!(bounds.min, [-0.5, 0.0, -1.5]);
  assert_eq!(bounds.max, [0.5, 2.0, 1.5]);
}

#[test]
fn an_outline_that_bends_inward_is_cut_into_triangles_that_cover_it() {
  let chevron = [
    (-2.0, 0.0),
    (0.0, 1.5),
    (2.0, 0.0),
    (1.7, 0.0),
    (0.0, 1.2),
    (-1.7, 0.0),
  ];
  let area: f64 = triangulate(&chevron)
    .iter()
    .map(|&[a, b, c]| {
      let (a, b, c) = (chevron[a], chevron[b], chevron[c]);

      ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)) / 2.0
    })
    .sum();

  // The big triangle less the small one cut from under it.
  let expected = 4.0 * 1.5 / 2.0 - 3.4 * 1.2 / 2.0;

  assert!(
    (area - expected).abs() < 1e-9,
    "area {area}, expected {expected}"
  );
}

#[test]
fn a_wall_with_a_doorway_and_a_window_cut_through_it_is_still_closed() {
  let mut wall = Lattice::new(
    &[0.0, 1.0, 1.9, 3.0, 3.9, 6.0],
    &[0.0, 0.9, 2.0, 2.1, 2.7],
    &[0.0, 0.4],
  );

  wall.fill((0.0, 6.0), (0.0, 2.7), (0.0, 0.4));
  wall.cut((1.0, 1.9), (0.0, 2.0), (0.0, 0.4));
  wall.cut((3.0, 3.9), (0.9, 2.1), (0.0, 0.4));

  let skin = wall.skin(Vec3::new);
  let faults = painted(&skin.shape_of(|_| true)).closed_faults();

  assert!(faults.is_empty(), "{faults:?}");
  // Nothing of the wall lies inside the doorway.
  assert!(
    !skin
      .points
      .iter()
      .any(|p| p.x > 1.01 && p.x < 1.89 && p.y < 1.99)
  );
}

#[test]
fn a_round_tower_wall_closes_on_itself_with_an_opening_across_the_seam() {
  let turn = std::f64::consts::TAU;
  let angles: Vec<f64> = (0..16).map(|at| turn * f64::from(at) / 16.0).collect();
  let mut tower = Lattice::wrapping(&angles, &[0.0, 2.0, 5.0], &[1.5, 2.0], turn);

  tower.fill((0.0, turn), (0.0, 5.0), (1.5, 2.0));
  tower.cut((-0.4, 0.4), (0.0, 2.0), (1.5, 2.0));

  let skin = tower
    .skin(|angle, height, radius| Vec3::new(radius * angle.sin(), height, radius * angle.cos()));
  let faults = painted(&skin.shape_of(|_| true)).closed_faults();

  assert!(faults.is_empty(), "{faults:?}");
}
