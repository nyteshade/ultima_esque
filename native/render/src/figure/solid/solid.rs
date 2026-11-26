//! A surface as points, normals and triangles.

use rules::character::Shape;

use super::capsule::capsule;
use super::cuboid::cuboid;
use super::cylinder::cylinder;
use super::sphere::sphere;

/// A surface centred on its own origin, in meters: x to the figure's +x side, y up, z the
/// way the figure faces. Every triangle is counter-clockwise seen from outside.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Solid {
  /// The corners.
  pub positions: Vec<[f64; 3]>,
  /// A unit vector pointing out of the surface at each corner.
  pub normals: Vec<[f64; 3]>,
  /// The triangles, each as three positions in `positions`.
  pub triangles: Vec<[u32; 3]>,
}

impl Solid {
  /// The surface of a shape, with the dimensions and the number of faces three.js is given
  /// for it in character.js. The faces are laid out as the form needs, not vertex for vertex
  /// as three.js lays them.
  #[must_use]
  pub fn of(shape: Shape) -> Self {
    match shape {
      Shape::Capsule {
        radius,
        middle,
        cap_segments,
        radial_segments,
      } => capsule(radius, middle, cap_segments, radial_segments),
      Shape::Cylinder {
        top_radius,
        bottom_radius,
        height,
        radial_segments,
      } => cylinder(top_radius, bottom_radius, height, radial_segments),
      Shape::Sphere {
        radius,
        width_segments,
        height_segments,
        polar_reach,
      } => sphere(radius, width_segments, height_segments, polar_reach),
      Shape::Cuboid {
        width,
        height,
        depth,
      } => cuboid(width, height, depth),
      // A cone is a cylinder that narrows to nothing at the top.
      Shape::Cone {
        radius,
        height,
        radial_segments,
      } => cylinder(0.0, radius, height, radial_segments),
    }
  }

  /// Adds a corner and says which position it has.
  pub(super) fn corner(&mut self, position: [f64; 3], normal: [f64; 3]) -> u32 {
    self.positions.push(position);
    self.normals.push(normal);

    // A figure's solids have a few hundred corners at most.
    u32::try_from(self.positions.len() - 1).unwrap_or(u32::MAX)
  }
}
