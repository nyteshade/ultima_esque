//! The mesh of a living thing.

use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::number::{index, narrow};
use crate::shape::Shape;

use super::hung::Hung;
use super::life_vertex::LifeVertex;

/// A living thing's corners and triangles. While it is being built every corner is
/// given in the thing's own space as it stands at rest (every bone unturned), so a
/// builder places parts where they are on the standing animal; [`LifeMesh::hung_from`]
/// then gives each corner from its own bone's pivot, as a renderer wants it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LifeMesh {
  /// Every corner.
  pub vertices: Vec<LifeVertex>,
  /// Three positions in `vertices` per triangle, counter-clockwise seen from outside.
  pub indices: Vec<u32>,
}

impl LifeMesh {
  /// A mesh with nothing in it.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// How many triangles the mesh has.
  #[must_use]
  pub fn triangle_count(&self) -> usize {
    self.indices.len() / CORNERS
  }

  /// Adds `shape`, lit by `shading` and painted with `paint`, as a part hung as `hung`
  /// says. Where faces round a point light alike they share a corner (see `Mesh::add`).
  pub fn add(&mut self, shape: &Shape, paint: &Paint, shading: Shading, hung: Hung) {
    self.add_shaded(shape, paint, shading, hung, |_| 1.0);
  }

  /// As [`LifeMesh::add`], with the colour of each corner shaded by `shade`: it is given
  /// the corner's place in the thing's own space and answers how much of the paint's
  /// colour to keep, 0–1. A hair's grooves are darkened this way.
  pub fn add_shaded(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    hung: Hung,
    shade: impl Fn(Vec3) -> f64,
  ) {
    self.add_tinted(shape, paint, shading, hung, move |at| [shade(at); 3]);
  }

  /// As [`LifeMesh::add_shaded`], with the colour of each corner tinted by `tint`: it is
  /// given the corner's place and answers how much of the paint's red, green and blue to
  /// keep, each 0–1. A face's lips are redder than its skin, and its sockets darker, on
  /// one shape that blends between them.
  pub fn add_tinted(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    hung: Hung,
    tint: impl Fn(Vec3) -> [f64; 3],
  ) {
    let mut painted = Mesh::new();

    painted.add_tinted(shape, paint, shading, |_| paint.along, tint);

    let first = self.vertices.len();
    // A thing has a few dozen bones at most: the place fits a byte.
    let bone = u8::try_from(hung.bone).unwrap_or(u8::MAX);
    let bone_b = u8::try_from(hung.bone_b).unwrap_or(u8::MAX);

    self
      .vertices
      .extend(painted.vertices.iter().map(|vertex| LifeVertex {
        position: vertex.position,
        normal: vertex.normal,
        color: vertex.color,
        roughness: narrow(vertex.surface.roughness()),
        bone,
        bone_b,
        weight_b: hung.weight_b,
        dye: hung.dye.number(),
        piece: hung.piece.number(),
        glow: vertex.surface == Surface::Glow,
      }));
    self
      .indices
      .extend(painted.indices.iter().map(|&corner| index(first) + corner));
  }

  /// As [`LifeMesh::add`], for a part whose bones change along it: `hung` says, for each
  /// corner's place in the thing's own space, which bone or pair of bones it follows. A
  /// limb blended from one bone to the next at a joint is added this way.
  pub fn add_by(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    hung: impl Fn(Vec3) -> Hung,
  ) {
    let mut painted = Mesh::new();

    painted.add(shape, paint, shading);

    let first = self.vertices.len();

    self.vertices.extend(painted.vertices.iter().map(|vertex| {
      let [x, y, z] = vertex.position.map(f64::from);
      let at = hung(Vec3::new(x, y, z));
      let bone = u8::try_from(at.bone).unwrap_or(u8::MAX);
      // A corner with no share of a second bone follows one bone only, and says so.
      let bone_b = if at.weight_b == 0 {
        bone
      } else {
        u8::try_from(at.bone_b).unwrap_or(u8::MAX)
      };

      LifeVertex {
        position: vertex.position,
        normal: vertex.normal,
        color: vertex.color,
        roughness: narrow(vertex.surface.roughness()),
        bone,
        bone_b,
        weight_b: at.weight_b,
        dye: at.dye.number(),
        piece: at.piece.number(),
        glow: vertex.surface == Surface::Glow,
      }
    }));
    self
      .indices
      .extend(painted.indices.iter().map(|&corner| index(first) + corner));
  }

  /// Adds every corner and triangle of `other` to this mesh, where it is: a part built on
  /// its own and then put on the whole.
  pub fn absorb(&mut self, other: Self) {
    let first = self.vertices.len();

    self.vertices.extend(other.vertices);
    self.indices.extend(
      other
        .indices
        .into_iter()
        .map(|corner| index(first) + corner),
    );
  }

  /// The mesh with every corner given from the pivot of its own bone at rest: `rest`
  /// holds where each bone's pivot is in the thing's own space, in the bones' order.
  /// A corner on a bone `rest` lacks is left where it is.
  #[must_use]
  pub fn hung_from(mut self, rest: &[Vec3]) -> Self {
    for vertex in &mut self.vertices {
      if let Some(pivot) = rest.get(usize::from(vertex.bone)) {
        let [x, y, z] = vertex.position;

        vertex.position = [
          narrow(f64::from(x) - pivot.x),
          narrow(f64::from(y) - pivot.y),
          narrow(f64::from(z) - pivot.z),
        ];
      }
    }

    self
  }

  /// The furthest any corner is from its own bone's pivot, in metres: however the thing
  /// is posed, no part of it is further than this from one of its bones.
  #[must_use]
  pub fn reach(&self) -> f64 {
    self
      .vertices
      .iter()
      .map(|vertex| {
        let [x, y, z] = vertex.position.map(f64::from);

        Vec3::new(x, y, z).length()
      })
      .fold(0.0, f64::max)
  }
}

/// Corners of a triangle.
const CORNERS: usize = 3;
