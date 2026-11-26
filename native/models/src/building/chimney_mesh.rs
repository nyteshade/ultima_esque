//! A chimney stack as a mesh.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::shape::{block, lathe};

use super::building_plan::{BuildingPlan, FLOOR_RISE};
use super::chimney::Chimney;

/// How far the capping course at the top of a stack oversails it, in metres: one
/// brick's projection.
const CAP_OVERSAIL: f64 = 0.05;

/// Height of the capping course, in metres: two courses of brick.
const CAP_HEIGHT: f64 = 0.15;

/// Height of a chimney pot, in metres.
const POT_HEIGHT: f64 = 0.35;

/// Outside radius of a chimney pot at its foot, in metres.
const POT_RADIUS: f64 = 0.14;

/// Thickness of a chimney pot's wall, in metres.
const POT_WALL: f64 = 0.025;

/// Sides of a chimney pot up close.
const POT_SIDES: usize = 12;

/// Colour of a fired clay chimney pot: terracotta, the browser version's roof tile
/// `#9c4a34` of `renderer/interiors/yard/building.js`.
const POT: [u8; 3] = [0x9c, 0x4a, 0x34];

impl BuildingPlan {
  /// The chimney: a stack from the ground floor up through the roof, a capping course
  /// and a pot that is a real tube. The stack itself ends at `chimney.top`; the capping
  /// and the pot stand on it.
  pub(super) fn chimney_mesh(&self, chimney: &Chimney, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let stack_top = chimney.top;
    let foot = Vec3::new(chimney.x, FLOOR_RISE, chimney.z);
    let stack = block(chimney.side, stack_top - FLOOR_RISE, chimney.side);

    mesh.add(&stack.moved(foot), &made.stack, Shading::Flat);

    if detail.shows(CAP_OVERSAIL) {
      let wide = chimney.side + CAP_OVERSAIL * 2.0;
      let cap = block(wide, CAP_HEIGHT, wide);
      let top = stack_top + CAP_HEIGHT;
      let (outer, inner) = (POT_RADIUS, POT_RADIUS - POT_WALL);
      let pot = lathe(
        &[
          (inner, top),
          (outer, top),
          (outer - POT_WALL, top + POT_HEIGHT),
          (inner - POT_WALL, top + POT_HEIGHT),
          (inner, top),
        ],
        detail.sides(POT_SIDES),
      );

      mesh.add(
        &cap.moved(Vec3::new(chimney.x, stack_top, chimney.z)),
        &made.stack,
        Shading::Flat,
      );
      mesh.add(
        &pot.moved(Vec3::new(chimney.x, 0.0, chimney.z)),
        &Paint::new(POT, Surface::Tile),
        Shading::Soft,
      );
    } else {
      let rest = block(chimney.side, CAP_HEIGHT + POT_HEIGHT, chimney.side);

      mesh.add(
        &rest.moved(Vec3::new(chimney.x, stack_top, chimney.z)),
        &made.stack,
        Shading::Flat,
      );
    }

    mesh
  }
}
