//! Stairs as meshes: each straight flight and ladder, and a round tower's stair of stone
//! treads built into its wall round a central post.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{nearest, real};
use crate::shape::{Shape, cuboid, cylinder};

use super::building_plan::{BuildingPlan, FOOTING_DEPTH, NEWEL_RADIUS};
use super::flight_mesh::RAIL_HEIGHT;
use super::lay::rod;
use super::stair::STAIR_WIDTH;
use super::stairwell::{SpiralFlight, Stairwell};

/// Thickness of a stone tread built into a tower wall, in metres: a 4-inch slab, as
/// cantilevered stairs have.
pub(super) const TREAD_THICKNESS: f64 = 0.1;

/// How much wider than its hole in the floors a tower's central post is, as a multiple:
/// enough to cover the hole's flat sides.
const POST_COVER: f64 = 1.15;

/// Sides of a tower's central post up close.
const POST_SIDES: usize = 12;

/// How many flat pieces each tread of a round stair is bent from: two keep its outer
/// edge within a few millimetres of the wall.
const TREAD_PIECES: usize = 2;

impl BuildingPlan {
  /// Every stair of the building as a closed mesh. A straight flight is joinery (see
  /// [`BuildingPlan::flight_mesh`]); a tower's is a tread per step, let into the wall,
  /// with the central post the floors are holed for.
  pub(super) fn stairs_mesh(&self, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();

    for flight in self.flights() {
      mesh.append(&self.flight_mesh(&flight, detail));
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
        &made.timber.along(Vec3::Y),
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

      if detail.shows(RAIL_IRON) {
        mesh.add(&self.spiral_rails(&flight), &made.iron, Shading::Flat);
      }
    }

    mesh
  }

  /// The iron rails of one flight of a winding stair: a post on the inner end of every
  /// tread with a handrail from post to post, and round the hole in the floor above a
  /// level rail along its inner side and across the end the flight passes under. They
  /// are what [`BuildingPlan::climbs`] gives as the flight's guards.
  fn spiral_rails(&self, flight: &SpiralFlight) -> Shape {
    let mut rails = Shape::new();
    let floor = self.floor_level(flight.storey);
    let upper = self.floor_level(flight.storey + 1);
    let inner = flight.reach - STAIR_WIDTH;
    let at = |angle: f64, reach: f64, height: f64| {
      Vec3::new(reach * angle.sin(), height, reach * angle.cos())
    };
    let middle_of = |step: usize| flight.start + flight.step_angle * (real(step) + 0.5);
    let mut before: Option<Vec3> = None;

    for step in 0..flight.steps {
      let tread = floor + flight.rise * real(step + 1);
      let top = at(middle_of(step), inner, tread + RAIL_HEIGHT);

      rails.merge(&rod(at(middle_of(step), inner, tread), top, RAIL_IRON));

      if let Some(last) = before {
        rails.merge(&rod(last, top, RAIL_IRON));
      }

      before = Some(top);
    }

    let hole = self.stairwells().into_iter().find_map(|well| match well {
      Stairwell::Sector { storey, from, to } if storey == flight.storey + 1 => Some((from, to)),
      _ => None,
    });

    if let Some((from, to)) = hole {
      // Posts stand on the floor at the hole's inner edge, a rail's height tall.
      let posts = nearest((to - from) * inner / GUARD_POSTS_APART).max(1);
      let mut before: Option<Vec3> = None;

      for post in 0..=posts {
        let angle = from + (to - from) * real(post) / real(posts);
        let top = at(angle, inner, upper + RAIL_HEIGHT);

        rails.merge(&rod(at(angle, inner, upper), top, RAIL_IRON));

        if let Some(last) = before {
          rails.merge(&rod(last, top, RAIL_IRON));
        }

        before = Some(top);
      }

      let far = at(from, flight.reach - RAIL_IRON, upper + RAIL_HEIGHT);

      rails.merge(&rod(
        at(from, flight.reach - RAIL_IRON, upper),
        far,
        RAIL_IRON,
      ));
      rails.merge(&rod(at(from, inner, upper + RAIL_HEIGHT), far, RAIL_IRON));
    }

    rails
  }
}

/// Thickness of a winding stair's iron rails and posts, in metres: inch-and-a-quarter
/// bar.
const RAIL_IRON: f64 = 0.03;

/// How far apart the posts round a winding stair's hole stand, in metres.
const GUARD_POSTS_APART: f64 = 0.6;
