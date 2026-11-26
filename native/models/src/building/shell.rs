//! The walls, floors and inside walls of a building as one closed, painted mesh.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::shape::{LatticeFace, LatticeSide};

use super::building_plan::{BuildingPlan, FLOOR_RISE, NEWEL_RADIUS};
use super::footprint::Footprint;
use super::shell_lattice::ShellCare;

/// How many flat faces a round tower's wall has up close: 32 leaves each face of a 4 m
/// tower under 0.4 m wide, where the eye stops reading corners.
const TOWER_SIDES: usize = 32;

/// How close to the top of the wall a cell must be for its upper face to be the wall's
/// top rather than a sill, in metres. Any small figure serves: nothing is cut that near
/// the top.
const TOP_SLACK: f64 = 1e-3;

/// What part of a building a face of its shell belongs to, which decides its paint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShellPart {
  /// The outside of an outside wall.
  Outside,
  /// The footing, below the ground floor.
  Plinth,
  /// The inside of an outside wall, or either side of an inside one.
  Inside,
  /// The side, sill or head of an opening, and the top of the wall.
  Reveal,
  /// The top of the ground floor.
  GroundFloor,
  /// The top of an upper floor.
  Boards,
  /// The underside of an upper floor.
  Ceiling,
}

impl ShellPart {
  /// Every part.
  const ALL: [Self; 7] = [
    Self::Outside,
    Self::Plinth,
    Self::Inside,
    Self::Reveal,
    Self::GroundFloor,
    Self::Boards,
    Self::Ceiling,
  ];
}

impl BuildingPlan {
  /// Which part of the building a face of the shell belongs to. `in_wall` says whether
  /// the face's cell is part of the outside wall, and `outward` whether the face looks
  /// away from the building's middle.
  fn part_of(&self, face: &LatticeFace, in_wall: bool, outward: bool, inward: bool) -> ShellPart {
    let height = face.cell[1];

    match (in_wall, face.side) {
      (true, _) if outward && height < FLOOR_RISE => ShellPart::Plinth,
      (true, _) if outward => ShellPart::Outside,
      (true, _) if inward => ShellPart::Inside,
      (true, _) => ShellPart::Reveal,
      (false, LatticeSide::HighV) if height < FLOOR_RISE => ShellPart::GroundFloor,
      (false, LatticeSide::HighV) => ShellPart::Boards,
      (false, LatticeSide::LowV) => ShellPart::Ceiling,
      (false, _) => ShellPart::Inside,
    }
  }

  /// The paint for a part of the shell.
  fn shell_paint(&self, part: ShellPart) -> Paint {
    let made = &self.materials;

    match part {
      ShellPart::Outside => made.wall,
      ShellPart::Plinth => made.plinth,
      ShellPart::Inside => made.plaster,
      ShellPart::Reveal => made.dressing,
      ShellPart::GroundFloor => made.floor,
      ShellPart::Boards => made.boards,
      ShellPart::Ceiling => made.timber,
    }
  }

  /// The walls, floors and inside walls as one closed mesh, with every door and window
  /// an empty hole through it. The far level leaves out what is inside; the horizon
  /// level leaves out the openings as well.
  #[must_use]
  pub fn shell(&self, detail: Detail) -> Mesh {
    let care = match detail.lod {
      Lod::Near | Lod::Middle => ShellCare::Whole,
      Lod::Far => ShellCare::Hollow,
      Lod::Horizon => ShellCare::Blank,
    };
    let wall = self.wall_thickness;
    let mut mesh = Mesh::new();
    let top = self.eaves();

    match self.footprint {
      Footprint::Rect { width, depth } => {
        let (inner_x, inner_z) = (width / 2.0 - wall, depth / 2.0 - wall);
        let skin = self.rect_lattice(width, depth, care).skin(Vec3::new);
        let part = |face: &LatticeFace| {
          let [x, _, z] = face.cell;
          let (east, west, south, north) = (x > inner_x, x < -inner_x, z > inner_z, z < -inner_z);
          let outward = match face.side {
            LatticeSide::HighU => east,
            LatticeSide::LowU => west,
            LatticeSide::HighW => south,
            LatticeSide::LowW => north,
            LatticeSide::LowV | LatticeSide::HighV => false,
          };
          // The inside face of a wall looks back across the building; in a corner cell,
          // which belongs to two walls, no face does.
          let inward = match face.side {
            LatticeSide::HighU => west && !south && !north,
            LatticeSide::LowU => east && !south && !north,
            LatticeSide::HighW => north && !east && !west,
            LatticeSide::LowW => south && !east && !west,
            LatticeSide::LowV | LatticeSide::HighV => false,
          };

          self.part_of(face, east || west || south || north, outward, inward)
        };

        for wanted in ShellPart::ALL {
          let shape = skin.shape_of(|face| part(face) == wanted);

          mesh.add(&shape, &self.shell_paint(wanted), Shading::Flat);
        }
      }
      Footprint::Round { radius, .. } => {
        let lattice = self.round_lattice(radius, detail.sides(TOWER_SIDES), care);
        let skin = lattice.skin(|angle, height, reach| {
          // The newel's hole keeps its radius; the wall follows the tower's taper.
          let out = if reach <= NEWEL_RADIUS {
            reach
          } else {
            reach + self.radius_at(height.min(top - TOP_SLACK)) - radius
          };

          Vec3::new(out * angle.sin(), height, out * angle.cos())
        });
        let part = |face: &LatticeFace| {
          let in_wall = face.cell[2] > radius - wall;

          self.part_of(
            face,
            in_wall,
            face.side == LatticeSide::HighW,
            face.side == LatticeSide::LowW,
          )
        };

        for wanted in ShellPart::ALL {
          let shape = skin.shape_of(|face| part(face) == wanted);

          mesh.add(&shape, &self.shell_paint(wanted), Shading::Soft);
        }
      }
    }

    mesh
  }
}
