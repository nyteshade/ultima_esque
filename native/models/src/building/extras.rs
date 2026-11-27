//! What particular kinds of building have beyond walls and a roof: a mill's sails, a
//! lighthouse's gallery.

use std::f64::consts::TAU;

use crate::detail::{Detail, Modelled};
use crate::landmark::{MILL_SAIL_LENGTH, Monument};
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::model::{Model, Motion, MovingPart};
use crate::number::real;
use crate::shape::{cylinder, lathe, torus, tube};

use super::building_kind::BuildingKind;
use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::shell::LEAST_ROUND_SIDES;

/// Height of a mill's windshaft above the top of its wall, in metres: inside the cap,
/// under its ridge.
const SHAFT_ABOVE_WALL: f64 = 0.9;

/// How far in front of the foot of the tower's wall the sails turn, in metres: the
/// tower is widest at the ground, so sails that clear its foot clear all of it.
const SAILS_CLEAR: f64 = 0.4;

/// Radius of a windshaft, in metres. Same value as the shaft in
/// `renderer/models/windmill.js`.
const SHAFT_RADIUS: f64 = 0.16;

/// Sides of a windshaft up close.
const SHAFT_SIDES: usize = 10;

/// How far a lighthouse's gallery stands out from the lamp room's wall, in metres: room
/// to walk round and clean the glass.
const GALLERY_WIDTH: f64 = 0.9;

/// Thickness of the gallery's deck, in metres.
const GALLERY_DECK: f64 = 0.15;

/// Height of the gallery's rail, in metres: 1.1, a guard rail's height.
const RAIL_HEIGHT: f64 = 1.1;

/// Thickness of the rail and its posts, in metres: inch-and-a-half iron.
const RAIL_IRON: f64 = 0.02;

/// How many posts carry the rail.
const RAIL_POSTS: usize = 16;

/// Sides of the gallery round the tower up close.
const GALLERY_SIDES: usize = 32;

impl BuildingPlan {
  /// The least height the sails of a mill built to this plan clear the ground by, in
  /// metres: the windshaft's height less a sail's length.
  #[must_use]
  pub fn sail_clearance(&self) -> f64 {
    self.eaves() + SHAFT_ABOVE_WALL - MILL_SAIL_LENGTH
  }

  /// Adds what this kind of building has beyond its walls and roof: a windmill's
  /// windshaft and its four sails (a part that turns), a lighthouse's railed gallery
  /// round the lamp room. Nothing for any other kind.
  pub(super) fn add_extras(&self, model: &mut Model, detail: Detail) {
    let Footprint::Round { radius, top_radius } = self.footprint else {
      return;
    };
    let made = &self.materials;

    match self.kind {
      BuildingKind::Windmill => {
        let hub = Vec3::new(0.0, self.eaves() + SHAFT_ABOVE_WALL, radius + SAILS_CLEAR);
        let shaft = tube(
          &[
            (Vec3::new(0.0, hub.y, 0.0), SHAFT_RADIUS),
            (hub, SHAFT_RADIUS),
          ],
          detail.sides(SHAFT_SIDES),
        );
        let sails = Monument::MillSails.model(detail);
        let (mut mesh, mut sheets) = (Mesh::new(), Mesh::new());
        let frame = crate::math::Frame::at(hub);

        mesh.append_placed(&sails.solid, &frame);
        sheets.append_placed(&sails.sheets, &frame);
        model
          .solid
          .add(&shaft, &made.timber.along(Vec3::Z), Shading::Soft);
        model.moving.push(MovingPart {
          mesh,
          sheets,
          pivot: hub,
          axis: Vec3::Z,
          motion: Motion::Sails,
        });
      }
      // The gallery is seen as far off as its width is, a dark ring under the lamp room.
      BuildingKind::Lighthouse if detail.shows(GALLERY_WIDTH) => {
        let floor = self.floor_level(self.storeys.len().saturating_sub(1));
        let (inner, outer) = (top_radius - GALLERY_DECK, top_radius + GALLERY_WIDTH);
        let sides = detail.sides(GALLERY_SIDES).max(LEAST_ROUND_SIDES);
        let deck = lathe(
          &[
            (inner, floor - GALLERY_DECK),
            (outer, floor - GALLERY_DECK),
            (outer, floor),
            (inner, floor),
            (inner, floor - GALLERY_DECK),
          ],
          sides,
        );

        model.solid.add(&deck, &made.iron, Shading::Soft);

        if detail.shows(RAIL_IRON) {
          let rail = torus(outer - RAIL_IRON, RAIL_IRON, sides, detail.sides(6));

          model.solid.add(
            &rail.moved(Vec3::Y * (floor + RAIL_HEIGHT)),
            &made.iron,
            Shading::Soft,
          );

          for post in 0..RAIL_POSTS {
            let angle = TAU * real(post) / real(RAIL_POSTS);
            let at = Vec3::new(
              (outer - RAIL_IRON) * angle.sin(),
              floor,
              (outer - RAIL_IRON) * angle.cos(),
            );

            model.solid.add(
              &cylinder(RAIL_IRON, RAIL_HEIGHT, detail.sides(6)).moved(at),
              &made.iron,
              Shading::Soft,
            );
          }
        }
      }
      _ => {}
    }
  }
}
