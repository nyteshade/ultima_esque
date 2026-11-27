//! The walls, floors and inside walls of a building as one closed, painted mesh.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::shape::{LatticeFace, LatticeSide};

use super::building_plan::{BuildingPlan, FLOOR_RISE, NEWEL_RADIUS};
use super::floors::{FLOOR_JOINT_TONE, FLOOR_MEAN_TONE};
use super::footprint::Footprint;
use super::masonry::JOINT_TONE;
use super::materials::WallBuild;
use super::shell_lattice::ShellCare;
use super::wall_side::WallSide;

/// How many flat faces a round tower's wall has up close: 48 leaves each face of a
/// 4 m tower about half a metre wide and under a centimetre inside the true circle, so
/// the stones laid on it bed into it.
const TOWER_SIDES: usize = 48;

/// The fewest flat faces anything round in a building is given, however far off. With
/// its corners on the circle a twelve-sided tower covers 4.5% less ground than the
/// circle and is 3.4% narrower across its flats; a hexagon covers 17% less, which
/// shows as the tower thinning where the levels change.
pub(super) const LEAST_ROUND_SIDES: usize = 12;

/// How close to the top of the wall a cell must be for its upper face to be the wall's
/// top rather than a sill, in metres. Any small figure serves: nothing is cut that near
/// the top.
const TOP_SLACK: f64 = 1e-3;

/// How much darker the underside of a floor's boards is than their top: unscrubbed and
/// smoked.
const CEILING_TONE: f64 = 0.7;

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
  fn shell_paint(&self, part: ShellPart, detail: Detail) -> Paint {
    let made = &self.materials;

    match part {
      // Behind a wall laid piece by piece, what shows is the joints.
      ShellPart::Outside if self.walls_are_laid(detail) => made.wall.toned(JOINT_TONE),
      ShellPart::Outside => self.wall_paint_from_afar(detail, None),
      ShellPart::Plinth => made.plinth,
      ShellPart::Inside => made.plaster,
      // The sides of an opening are what the wall is made of there: dressed stone in a
      // stone or brick wall, the planks of a boarded one, the studs of a framed one,
      // the render of a mud one.
      ShellPart::Reveal => match made.build {
        WallBuild::Stone | WallBuild::Brick => made.dressing,
        WallBuild::Timber => made.plaster,
        WallBuild::Framed => made.timber,
        WallBuild::MudBrick => made.wall,
      },
      ShellPart::GroundFloor if self.floors_are_laid(detail) => made.floor.toned(FLOOR_JOINT_TONE),
      ShellPart::GroundFloor => made.floor.toned(FLOOR_MEAN_TONE),
      ShellPart::Boards if self.floors_are_laid(detail) && !self.footprint.is_round() => {
        made.boards.toned(FLOOR_JOINT_TONE)
      }
      ShellPart::Boards => made.boards.toned(FLOOR_MEAN_TONE),
      // The underside of a rectangular building's upper floor is its boards, seen
      // between the joists; a tower's is a ceiling of its own.
      ShellPart::Ceiling if self.footprint.is_round() => made.timber,
      ShellPart::Ceiling => made.boards.toned(CEILING_TONE),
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

        // Boards run level along whatever upright face they clad, and along the
        // building's length on a floor or a ceiling: a face looking east or west runs
        // north-south, one looking north or south runs east-west.
        let lengthwise = if width >= depth { Vec3::X } else { Vec3::Z };
        let faces = [
          (LatticeSide::HighU, Vec3::Z, Some(WallSide::East)),
          (LatticeSide::LowU, Vec3::Z, Some(WallSide::West)),
          (LatticeSide::HighW, Vec3::X, Some(WallSide::South)),
          (LatticeSide::LowW, Vec3::X, Some(WallSide::North)),
          (LatticeSide::HighV, lengthwise, None),
          (LatticeSide::LowV, lengthwise, None),
        ];

        for wanted in ShellPart::ALL {
          for (looks, grain, wall_side) in faces {
            let shape = skin.shape_of(|face| part(face) == wanted && face.side == looks);
            // The stand-in for the horizon paints each wall with what its own openings
            // make of it: a street front full of windows is darker than a blank side.
            let paint = match wall_side {
              Some(side) if wanted == ShellPart::Outside && detail.lod == Lod::Horizon => {
                self.wall_paint_from_afar(detail, Some(side))
              }
              _ => self.shell_paint(wanted, detail),
            };

            mesh.add(&shape, &paint.along(grain), Shading::Flat);
          }
        }
      }
      Footprint::Round { radius, .. } => {
        let sides = detail.sides(TOWER_SIDES).max(LEAST_ROUND_SIDES);
        let lattice = self.round_lattice(radius, sides, care);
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

        // A tower is smoothed round its circumference. The stand-in for the horizon
        // has so few rows that smoothing would also average each step of a tapering
        // wall with the upright face below it and turn the step from the sky, so it
        // keeps each face's own facing, as the finer rungs' many rows nearly do.
        let shading = if detail.lod == Lod::Horizon {
          Shading::Flat
        } else {
          Shading::Soft
        };

        for wanted in ShellPart::ALL {
          let shape = skin.shape_of(|face| part(face) == wanted);

          // Boards round a tower run round it; its floors' and ceilings' boards run
          // east-west.
          mesh.add_along(
            &shape,
            &self.shell_paint(wanted, detail),
            shading,
            |point| {
              let round = Vec3::new(point.z, 0.0, -point.x).unit_or(Vec3::X);

              if matches!(
                wanted,
                ShellPart::Boards | ShellPart::GroundFloor | ShellPart::Ceiling
              ) {
                Vec3::X
              } else {
                round
              }
            },
          );
        }
      }
    }

    mesh
  }
}
