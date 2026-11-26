//! Stairs as meshes: a straight flight of solid steps, and a round tower's stair of
//! stone treads built into its wall round a central post.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::real;
use crate::shape::{cuboid, cylinder};

use super::building_plan::{BuildingPlan, FOOTING_DEPTH, NEWEL_RADIUS};
use super::stair::{STAIR_WIDTH, STEP_GOING, Stair};
use super::wall_side::WallSide;

/// Thickness of a stone tread built into a tower wall, in metres: a 4-inch slab, as
/// cantilevered stairs have.
const TREAD_THICKNESS: f64 = 0.1;

/// How much wider than its hole in the floors a tower's central post is, as a multiple:
/// enough to cover the hole's flat sides.
const POST_COVER: f64 = 1.15;

/// Sides of a tower's central post up close.
const POST_SIDES: usize = 12;

/// How many flat pieces each tread of a round stair is bent from: two keep its outer
/// edge within a few millimetres of the wall.
const TREAD_PIECES: usize = 2;

impl BuildingPlan {
  /// Every stair of the building as a closed mesh. A straight flight is a run of solid
  /// steps, each rising from the floor; a tower's is a tread per step, let into the wall,
  /// with the central post the floors are holed for.
  pub(super) fn stairs_mesh(&self, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();

    for stair in &self.stairs {
      if let Stair::Straight {
        from_storey,
        foot_x,
        foot_z,
        toward,
      } = *stair
      {
        let (steps, rise) = self.steps_of(from_storey);
        let floor = self.floor_level(from_storey);
        let (on, half) = (toward.outward(), STAIR_WIDTH / 2.0);
        let across = if matches!(toward, WallSide::South | WallSide::North) {
          Vec3::X
        } else {
          Vec3::Z
        };

        for step in 0..steps {
          let near =
            Vec3::new(foot_x, floor, foot_z) + on * (real(step) * STEP_GOING) - across * half;
          let far = Vec3::new(foot_x, floor + rise * real(step + 1), foot_z)
            + on * (real(step + 1) * STEP_GOING)
            + across * half;
          let low = Vec3::new(near.x.min(far.x), near.y, near.z.min(far.z));
          let high = Vec3::new(near.x.max(far.x), far.y, near.z.max(far.z));

          mesh.add(&cuboid(low, high), &made.boards, Shading::Flat);
        }
      }
    }

    let flights = self.spiral_flights();

    if !flights.is_empty() {
      let post = cylinder(
        NEWEL_RADIUS * POST_COVER,
        self.eaves() + FOOTING_DEPTH,
        detail.sides(POST_SIDES),
      );

      mesh.add(
        &post.moved(Vec3::Y * -FOOTING_DEPTH),
        &made.timber,
        Shading::Soft,
      );
    }

    for flight in flights {
      let floor = self.floor_level(flight.storey);

      if !detail.shows(flight.rise) {
        continue;
      }

      for step in 0..flight.steps {
        let top = floor + flight.rise * real(step + 1);

        for piece in 0..TREAD_PIECES {
          let arc = flight.step_angle / real(TREAD_PIECES);
          let from = flight.start + flight.step_angle * real(step) + arc * real(piece);
          // A box in angle, height and radius, bent round the tower.
          let tread = cuboid(
            Vec3::new(from, top - TREAD_THICKNESS, flight.reach - STAIR_WIDTH),
            Vec3::new(from + arc, top, flight.reach),
          )
          .bent(|point| Vec3::new(point.z * point.x.sin(), point.y, point.z * point.x.cos()));

          mesh.add(&tread, &made.dressing, Shading::Flat);
        }
      }
    }

    mesh
  }
}
