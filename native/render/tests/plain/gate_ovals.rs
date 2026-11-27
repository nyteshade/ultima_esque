//! The gates of light at the waystones as the GPU is handed them.

use render::{Camera, GateInstance, GateOval, OvalMesh};

/// A gate standing at a place, turned `turn` radians, of a silver light.
fn gate_at(east: f64, south: f64, turn: f64) -> GateOval {
  GateOval {
    position: [east, 42.0, south],
    turn,
    color: [0.78, 0.86, 1.0],
  }
}

#[test]
fn an_oval_is_a_fan_of_forty_triangles_one_meter_across() {
  let mesh = OvalMesh::build(OvalMesh::SIDES);

  assert_eq!(mesh.corners.len(), 41);
  assert_eq!(mesh.indices.len(), 40 * 3);
  assert_eq!(mesh.corners[0], [0.0, 0.0]);

  for corner in &mesh.corners[1..] {
    let out = f64::from(corner[0]).hypot(f64::from(corner[1]));

    assert!((out - OvalMesh::RADIUS).abs() < 1e-6, "{corner:?}");
  }

  // Every triangle starts at the middle and names corners there are; the last joins the
  // first.
  assert!(mesh.indices.chunks(3).all(|triangle| triangle[0] == 0));
  assert!(mesh.indices.iter().all(|index| usize::from(*index) < 41));
  assert_eq!(mesh.indices[mesh.indices.len() - 3..], [0, 40, 1]);
}

#[test]
fn too_few_sides_or_too_many_make_no_oval() {
  for sides in [0, 2, 70_000] {
    let mesh = OvalMesh::build(sides);

    assert!(mesh.corners.is_empty() && mesh.indices.is_empty());
  }
}

#[test]
fn a_gate_is_two_ovals_crossed_at_right_angles_the_first_in_its_rings_plane() {
  let camera = Camera::new(100.0, 50.0, 200.0, 0.0, 0.0);
  let map = (5120.0, 5120.0);

  // Unturned, the ring stands across the east-west line.
  let unturned = GateInstance::shown(&[gate_at(110.0, 230.0, 0.0)], &camera, map);

  assert_eq!(unturned.len(), 2);
  assert_eq!(unturned[0].center, [10.0, 42.0, 30.0]);
  assert_eq!(unturned[0].center, unturned[1].center);
  assert_eq!(unturned[0].across, [1.0, 0.0]);
  assert_eq!(unturned[1].across, [0.0, 1.0]);
  assert_eq!(unturned[0].color, [0.78, 0.86, 1.0]);

  // However it is turned, the two stay unit vectors square to each other.
  for turn in [0.3, 1.0, 2.5, -4.0] {
    let [first, second] = GateInstance::shown(&[gate_at(0.0, 0.0, turn)], &camera, map)[..] else {
      panic!("a gate is two ovals");
    };
    let dot = first.across[0] * second.across[0] + first.across[1] * second.across[1];

    assert!(dot.abs() < 1e-6, "turned {turn}");
    assert!((first.across[0].hypot(first.across[1]) - 1.0).abs() < 1e-6);
  }
}

#[test]
fn a_gate_is_drawn_at_its_copy_nearest_the_camera_and_a_dark_one_not_at_all() {
  // The camera is 20 m inside the map's east edge; the gate 30 m inside its west.
  let camera = Camera::new(5100.0, 50.0, 200.0, 0.0, 0.0);
  let shown = GateInstance::shown(
    &[
      gate_at(30.0, 200.0, 0.0),
      GateOval {
        color: [0.0; 3],
        ..gate_at(5090.0, 200.0, 0.0)
      },
    ],
    &camera,
    (5120.0, 5120.0),
  );

  assert_eq!(shown.len(), 2);
  assert_eq!(shown[0].center, [50.0, 42.0, 0.0]);
}
