//! The figure's solids and its mesh. Where a pose puts its joints is in `figure_joints.rs`.

use glam::Vec3;
use render::{FigureMesh, Solid};
use rules::character::{Figure, Joint, Shape};

/// How far a normal's length may be from 1, and how far a point may be from where the
/// arithmetic puts it, in meters: double-precision sines and cosines of sizes near 1.
const TOLERANCE: f64 = 1e-9;

/// The lowest and highest point of a solid along each axis.
fn bounds(solid: &Solid) -> ([f64; 3], [f64; 3]) {
  let mut low = [f64::INFINITY; 3];
  let mut high = [f64::NEG_INFINITY; 3];

  for position in &solid.positions {
    for axis in 0..3 {
      low[axis] = low[axis].min(position[axis]);
      high[axis] = high[axis].max(position[axis]);
    }
  }

  (low, high)
}

/// Requires a solid's normals to be of length 1 and every triangle that has any area to
/// face the way its corners' normals point, which for these forms is outward. Returns how
/// many triangles had area.
fn faces_outward(solid: &Solid) -> usize {
  let mut faces = 0;

  for normal in &solid.normals {
    let length = normal.iter().map(|part| part * part).sum::<f64>().sqrt();

    assert!(
      (length - 1.0).abs() < TOLERANCE,
      "a normal of length {length}"
    );
  }

  for triangle in &solid.triangles {
    let [a, b, c] = triangle.map(|corner| solid.positions[corner as usize]);
    let edge = |from: [f64; 3], to: [f64; 3]| [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let (u, v) = (edge(a, b), edge(a, c));
    let face = [
      u[1] * v[2] - u[2] * v[1],
      u[2] * v[0] - u[0] * v[2],
      u[0] * v[1] - u[1] * v[0],
    ];

    // A triangle at a pole has two corners in one place and no area: it faces nowhere.
    if face.iter().map(|part| part * part).sum::<f64>().sqrt() < 1e-12 {
      continue;
    }

    for corner in triangle {
      let normal = solid.normals[*corner as usize];
      let along: f64 = (0..3).map(|axis| face[axis] * normal[axis]).sum();

      assert!(along > 0.0, "a triangle faces inward: {triangle:?}");
    }

    faces += 1;
  }

  faces
}

#[test]
fn every_solid_of_the_traveller_faces_outward_with_unit_normals() {
  let figure = Figure::traveller();
  let (mut solids, mut faces) = (0, 0);

  for part in &figure.parts {
    faces += faces_outward(&Solid::of(part.shape));
    solids += 1;
  }

  assert_eq!(solids, 27);
  assert!(
    faces > 1500,
    "only {faces} triangles with area were checked"
  );
}

#[test]
fn a_capsule_is_its_middle_and_a_radius_at_each_end() {
  let solid = Solid::of(Shape::Capsule {
    radius: 0.075,
    middle: 0.365,
    cap_segments: 3,
    radial_segments: 8,
  });
  let (low, high) = bounds(&solid);

  assert!((high[1] - (0.365 / 2.0 + 0.075)).abs() < TOLERANCE);
  assert!((low[1] + (0.365 / 2.0 + 0.075)).abs() < TOLERANCE);
  assert!((high[0] - 0.075).abs() < TOLERANCE && (high[2] - 0.075).abs() < TOLERANCE);
  // Two caps of three rings each and the cylinder between them, eight faces round.
  assert_eq!(solid.triangles.len(), (3 + 1 + 3) * 8 * 2);
}

#[test]
fn a_box_a_cylinder_a_cone_and_a_cap_of_a_sphere_have_the_sizes_they_are_given() {
  let cuboid = Solid::of(Shape::Cuboid {
    width: 0.46,
    height: 0.85,
    depth: 0.05,
  });
  let cylinder = Solid::of(Shape::Cylinder {
    top_radius: 0.2,
    bottom_radius: 0.22,
    height: 0.24,
    radial_segments: 10,
  });
  let cone = Solid::of(Shape::Cone {
    radius: 0.075,
    height: 0.05,
    radial_segments: 4,
  });
  let cap = Solid::of(Shape::Sphere {
    radius: 0.132,
    width_segments: 12,
    height_segments: 8,
    polar_reach: std::f64::consts::PI * 0.55,
  });

  assert_eq!(
    bounds(&cuboid),
    ([-0.23, -0.425, -0.025], [0.23, 0.425, 0.025])
  );
  assert_eq!((cuboid.positions.len(), cuboid.triangles.len()), (24, 12));

  let (low, high) = bounds(&cylinder);

  assert_eq!(
    (low[1].to_bits(), high[1].to_bits()),
    ((-0.12_f64).to_bits(), 0.12_f64.to_bits())
  );
  assert!(
    (high[2] - 0.22).abs() < TOLERANCE,
    "the wider end is the bottom"
  );
  // Ten faces round the side, and ten in each flat end.
  assert_eq!(cylinder.triangles.len(), 10 * 2 + 10 + 10);

  // A cone has a side and one flat end, and comes to a point at the top.
  assert_eq!(cone.triangles.len(), 4 * 2 + 4);
  assert_eq!(bounds(&cone).1[1].to_bits(), 0.025_f64.to_bits());

  let (low, high) = bounds(&cap);

  assert!((high[1] - 0.132).abs() < TOLERANCE);
  // 0.55 of the way from pole to pole is a little below the middle.
  assert!((low[1] - 0.132 * (std::f64::consts::PI * 0.55).cos()).abs() < TOLERANCE);
  assert!(low[1] < 0.0 && low[1] > -0.03);
}

#[test]
fn the_mesh_holds_every_part_in_its_joints_frame_and_its_own_colour() {
  let figure = Figure::traveller();
  let mesh = FigureMesh::build(&figure).unwrap();
  let mut by_joint = [0; 10];

  assert!(mesh.vertices.len() > 1000 && mesh.vertices.len() < 3000);
  assert_eq!(mesh.indices.len() % 3, 0);
  assert!(
    mesh
      .indices
      .iter()
      .all(|index| usize::from(*index) < mesh.vertices.len())
  );

  for vertex in &mesh.vertices {
    by_joint[vertex.joint as usize] += 1;
    assert!(
      vertex
        .color
        .iter()
        .all(|channel| (0.0..=1.0).contains(channel))
    );
  }

  assert!(
    by_joint.iter().all(|vertices| *vertices > 0),
    "{by_joint:?}"
  );

  // Moved and turned into place, every part still faces outward: a part turned the wrong
  // way round would be drawn inside out.
  for triangle in mesh.indices.as_chunks::<3>().0 {
    let [a, b, c] = triangle.map(|corner| mesh.vertices[usize::from(corner)]);
    let face = (Vec3::from(b.position) - Vec3::from(a.position))
      .cross(Vec3::from(c.position) - Vec3::from(a.position));

    if face.length() > 1e-9 {
      assert!(
        face.dot(Vec3::from(a.normal)) > 0.0,
        "a triangle of joint {} at {:?} faces inward",
        a.joint,
        a.position
      );
    }
  }
  // A thigh hangs below its hip: every vertex of a hip's part is under the hinge.
  assert!(
    mesh
      .vertices
      .iter()
      .filter(|vertex| vertex.joint as usize == Joint::Hip0.index())
      .all(|vertex| vertex.position[1] < 0.08 && vertex.position[1] > -0.5)
  );
}
