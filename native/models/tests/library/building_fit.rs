//! The promises a building's one plan makes (its doors' are in `building_doors.rs`): no
//! wall crosses an opening, a window is one hole seen from both sides, and the inside is the
//! outside less the walls.

use models::{BuildingPlan, Detail, Fill, Footprint, Frame, Lod, Mesh, Opening, Vec3, WallRef};

use crate::building_plans::every_plan;

/// How far inside an opening's faces the space that must be empty starts, in metres:
/// a centimetre, so a wall face lying exactly on the opening's edge does not count.
const INSIDE: f64 = 0.01;

/// A point of the building as (along the wall, up, out of the wall) in an opening's own
/// frame.
pub(crate) fn local(frame: &Frame, point: Vec3) -> Vec3 {
  let from = point - frame.origin;

  Vec3::new(from.dot(frame.x), from.dot(frame.y), from.dot(frame.z))
}

/// True when any of a spread of points across a triangle lies inside the open space of
/// an opening: its width and height, and the wall's thickness, each shrunk by
/// [`INSIDE`].
fn crosses(plan: &BuildingPlan, opening: &Opening, frame: &Frame, corners: [Vec3; 3]) -> bool {
  let (behind, ahead) = plan.opening_reach(opening);
  let half = opening.width / 2.0 - INSIDE;
  let [a, b, c] = corners.map(|corner| local(frame, corner));
  let low = Vec3::new(
    a.x.min(b.x).min(c.x),
    a.y.min(b.y).min(c.y),
    a.z.min(b.z).min(c.z),
  );
  let high = Vec3::new(
    a.x.max(b.x).max(c.x),
    a.y.max(b.y).max(c.y),
    a.z.max(b.z).max(c.z),
  );

  // Most triangles are nowhere near the opening: the box they fit in misses it.
  if low.x > half
    || high.x < -half
    || low.y > opening.height - INSIDE
    || high.y < INSIDE
    || low.z > ahead - INSIDE
    || high.z < -behind + INSIDE
  {
    return false;
  }

  (0..=8).any(|i| {
    (0..=8 - i).any(|j| {
      let (u, v) = (f64::from(i) / 8.0, f64::from(j) / 8.0);
      let point = a * u + b * v + c * (1.0 - u - v);

      point.x.abs() < half
        && point.y > INSIDE
        && point.y < opening.height - INSIDE
        && point.z > -behind + INSIDE
        && point.z < ahead - INSIDE
    })
  })
}

/// Where the line from `from` to `to` passes through a triangle, if it does.
fn pierces(from: Vec3, to: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
  let (along, edge_ab, edge_ac) = (to - from, b - a, c - a);
  let across = along.cross(edge_ac);
  let facing = edge_ab.dot(across);

  if facing.abs() < 1e-12 {
    return false;
  }

  let offset = from - a;
  let u = offset.dot(across) / facing;
  let turned = offset.cross(edge_ab);
  let v = along.dot(turned) / facing;
  let t = edge_ac.dot(turned) / facing;

  u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < 1.0
}

/// How many triangles of a mesh the line from `from` to `to` passes through.
fn pierced(mesh: &Mesh, from: Vec3, to: Vec3) -> usize {
  mesh
    .triangles()
    .filter(|&corners| pierces(from, to, corners))
    .count()
}

#[test]
fn no_wall_crosses_an_opening_and_each_is_one_hole_through_its_wall() {
  let mut openings = 0;

  for (name, plan) in every_plan().into_iter().step_by(5) {
    let shell = plan.shell(Detail::stock(Lod::Near));

    for opening in &plan.openings {
      let frame = plan
        .opening_frame(opening)
        .expect("a frame for every opening");
      let (behind, ahead) = plan.opening_reach(opening);
      let middle = Vec3::Y * (opening.height / 2.0);
      let through = (
        frame.point(middle - Vec3::Z * (behind + 0.3)),
        frame.point(middle + Vec3::Z * (ahead + 0.3)),
      );
      // The same line a pier's width beside the opening goes through solid wall.
      let aside = Vec3::X * (opening.width / 2.0 + 0.1);
      let beside = (
        frame.point(middle + aside - Vec3::Z * (behind + 0.3)),
        frame.point(middle + aside + Vec3::Z * (ahead + 0.3)),
      );

      assert!(
        !shell
          .triangles()
          .any(|corners| crosses(&plan, opening, &frame, corners)),
        "{name}: wall geometry crosses the opening at {}",
        opening.along
      );
      assert_eq!(
        pierced(&shell, through.0, through.1),
        0,
        "{name}: an opening is not a hole"
      );
      assert_eq!(
        pierced(&shell, beside.0, beside.1),
        2,
        "{name}: no wall beside an opening"
      );
      openings += 1;
    }
  }

  assert!(openings > 800, "only {openings} openings were tried");
}

#[test]
fn the_inside_of_a_building_is_its_outside_less_the_thickness_of_its_walls() {
  let mut measured = 0;

  for (name, plan) in every_plan().into_iter().step_by(3) {
    let shell = plan.shell(Detail::stock(Lod::Near));
    let wall = plan.wall_thickness;
    // The inside faces of the outside walls are the plastered ones (boards, in a timber
    // building); the floor is whatever the ground floor is laid with.
    let inside = plan.materials.plaster.surface;
    let (west, east, north, south) = plan.interior(0);

    match plan.footprint {
      Footprint::Rect { width, depth } => {
        assert!(
          (east - west - (width - wall * 2.0)).abs() < 1e-9,
          "{name}: room width"
        );
        assert!(
          (south - north - (depth - wall * 2.0)).abs() < 1e-9,
          "{name}: room depth"
        );

        // In the mesh: the faces that look inward off the east and west walls stand
        // exactly the room's width apart, and likewise north and south.
        let reach = |axis: usize, sign: f32| {
          shell
            .vertices
            .iter()
            .filter(|v| v.surface == inside && (v.normal[axis] + sign).abs() < 1e-3)
            .map(|v| f64::from(v.position[axis]) * f64::from(sign))
            .fold(f64::NEG_INFINITY, f64::max)
        };

        if plan.materials.wall.surface != inside {
          assert!(
            (reach(0, 1.0) - east).abs() < 1e-4,
            "{name}: east wall's inside face at {}",
            reach(0, 1.0)
          );
          assert!(
            (reach(0, -1.0) + west).abs() < 1e-4,
            "{name}: west wall's inside face"
          );
          assert!(
            (reach(2, 1.0) - south).abs() < 1e-4,
            "{name}: south wall's inside face"
          );
          assert!(
            (reach(2, -1.0) + north).abs() < 1e-4,
            "{name}: north wall's inside face"
          );
        }

        // The outside faces stand the footprint apart.
        let bounds = shell.bounds().expect("a shell has corners");

        assert!(
          (bounds.max[0] - bounds.min[0] - width).abs() < 1e-4,
          "{name}: outside width"
        );
        assert!(
          (bounds.max[2] - bounds.min[2] - depth).abs() < 1e-4,
          "{name}: outside depth"
        );
      }
      Footprint::Round { radius, .. } => {
        let floor = plan.floor_level(0);
        // On the ground floor the inward faces of the wall stand at the outside radius
        // less the wall.
        let nearest = shell
          .vertices
          .iter()
          .filter(|v| v.surface == inside)
          .filter(|v| {
            f64::from(v.position[1]) > floor + 0.5 && f64::from(v.position[1]) < floor + 1.5
          })
          .map(|v| f64::from(v.position[0]).hypot(f64::from(v.position[2])))
          .fold(f64::INFINITY, f64::min);

        assert!((east - (radius - wall)).abs() < 1e-9, "{name}: room radius");

        // A timber tower's inside is boarded like its outside and cannot be told apart
        // by its surface.
        if plan.materials.wall.surface != inside {
          assert!(
            (nearest - (radius - wall)).abs() < 1e-3,
            "{name}: the wall's inside face at {nearest}"
          );
        }
      }
    }

    // Every piece of furniture stands inside the room.
    for placed in &plan.furniture {
      let (west, east, north, south) = plan.interior(placed.storey);

      assert!(
        placed.x > west && placed.x < east && placed.z > north && placed.z < south,
        "{name}: furniture outside the walls"
      );
    }

    measured += 1;
  }

  // Every third of the plans of every kind, seed and style.
  assert_eq!(measured, every_plan().len().div_ceil(3), "plans measured");
}

#[test]
fn a_window_seen_from_outside_is_the_same_window_seen_from_inside() {
  let mut windows = 0;

  for (name, plan) in every_plan().into_iter().step_by(7) {
    let fabric = plan.fabric(Detail::stock(Lod::Near));

    for opening in plan
      .openings
      .iter()
      .filter(|o| !matches!(o.wall, WallRef::Partition(_)))
    {
      let Fill::Window(fill) = &opening.fill else {
        continue;
      };
      let frame = plan
        .opening_frame(opening)
        .expect("a frame for every opening");
      let (behind, ahead) = plan.opening_reach(opening);
      // A line through the lower pane, clear of the glazing bars and through the middle
      // of a leaded quarry, from inside the room to outside: glazed, it meets the two
      // faces of one pane of glass and nothing else. An unglazed slit is looked through
      // along its middle, since its cheeks splay in to a loop a hand wide at the
      // outside face (the first pass looked a quarter of the way across, where a real
      // loop is solid stone): nothing at all.
      let across = if fill.glazed {
        opening.width / 4.0
      } else {
        0.0
      };
      let through = Vec3::new(across, opening.height / 4.0, 0.0);
      let from = frame.point(through - Vec3::Z * (behind + 0.2));
      let to = frame.point(through + Vec3::Z * (ahead + 0.2));

      assert_eq!(
        pierced(&fabric.solid, from, to),
        if fill.glazed { 2 } else { 0 },
        "{name}: the window at {}",
        opening.along
      );
      windows += 1;
    }
  }

  assert!(windows > 500, "only {windows} windows were looked through");
}
