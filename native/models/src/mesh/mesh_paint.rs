//! Lighting and painting a bare shape into a mesh.

use crate::math::Vec3;
use crate::number::{index, narrow, place};
use crate::shape::{Shape, scatter};

use super::mesh::Mesh;
use super::paint::Paint;
use super::shading::Shading;
use super::vertex::Vertex;

/// Seed of the mottling, so a paint's colour wanders differently from the way a shape is
/// roughened at the same points. Any fixed number serves.
const MOTTLE_SEED: u32 = 0x6d6f_7474;

/// Two normals closer than this, as a difference in any part, are one normal: far finer
/// than the eye or an `f32` can tell apart, and it lets corners that light alike be
/// shared.
const SAME_NORMAL: f64 = 1e-6;

impl Mesh {
  /// Adds `shape`, lit by `shading` and painted with `paint`. Corners where the faces
  /// around a point light alike are shared; where they do not, the point is given one
  /// corner per way of lighting, so a hard edge is hard and a round one round.
  pub fn add(&mut self, shape: &Shape, paint: &Paint, shading: Shading) {
    let along = paint.along;

    self.add_shaded(shape, paint, shading, |_| along, |_| 1.0);
  }

  /// As [`Mesh::add`], for a part that bends: `along` says which way the part runs at
  /// each of its points (the tangent of a limb's path there), in place of the paint's
  /// one direction, so the grain follows the bend. A zero direction leaves a point
  /// without one.
  pub fn add_along(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    along: impl Fn(Vec3) -> Vec3,
  ) {
    self.add_shaded(shape, paint, shading, along, |_| 1.0);
  }

  /// As [`Mesh::add_along`], with the colour of each corner shaded by `shade` as well: it
  /// is given the corner's point and answers how much of the paint's colour to keep, 0–1,
  /// which is how a groove in a surface is darkened without a texture.
  pub fn add_shaded(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    along: impl Fn(Vec3) -> Vec3,
    shade: impl Fn(Vec3) -> f64,
  ) {
    self.add_tinted(shape, paint, shading, along, move |at| [shade(at); 3]);
  }

  /// As [`Mesh::add_shaded`], with the colour of each corner tinted by `tint` instead of
  /// only darkened by `shade`: it answers how much of the paint's red, green and blue to
  /// keep, each 0–1. A face's lips are redder than its skin this way, and its eye sockets
  /// darker, on one shape that blends across both.
  pub fn add_tinted(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    along: impl Fn(Vec3) -> Vec3,
    tint: impl Fn(Vec3) -> [f64; 3],
  ) {
    self.add_leant(shape, paint, shading, along, tint, |_, normal| normal);
  }

  /// As [`Mesh::add_tinted`], with each corner lit by a normal of its own: `lean` is
  /// given the corner's point and the normal its faces give it, and answers the normal
  /// the corner is lit by. The paint is worked out from the faces' own normal, so a
  /// shape's colour is what it was; only the way it takes the light changes. A mass of
  /// growth is lit this way, its corners' normals leant out of the plant and upward.
  pub fn add_leant(
    &mut self,
    shape: &Shape,
    paint: &Paint,
    shading: Shading,
    along: impl Fn(Vec3) -> Vec3,
    tint: impl Fn(Vec3) -> [f64; 3],
    lean: impl Fn(Vec3, Vec3) -> Vec3,
  ) {
    let facing: Vec<Vec3> = shape
      .triangles
      .iter()
      .map(|triangle| {
        let [a, b, c] = triangle.map(|corner| shape.points.get(place(corner)).copied());

        match (a, b, c) {
          (Some(a), Some(b), Some(c)) => (b - a).cross(c - a),
          _ => Vec3::ZERO,
        }
      })
      .collect();
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); shape.points.len()];

    for (face, triangle) in shape.triangles.iter().enumerate() {
      for &corner in triangle {
        if let Some(faces) = around.get_mut(place(corner)) {
          faces.push(face);
        }
      }
    }

    let blend = shading.blend_cosine();
    let mut made: Vec<Vec<(Vec3, u32)>> = vec![Vec::new(); shape.points.len()];

    for (face, triangle) in shape.triangles.iter().enumerate() {
      let own = facing[face].unit_or(Vec3::Y);

      for &corner in triangle {
        let at = place(corner);
        let (Some(&point), Some(faces), Some(known)) =
          (shape.points.get(at), around.get(at), made.get_mut(at))
        else {
          continue;
        };
        let normal = faces
          .iter()
          .filter(|&&other| other == face || facing[other].unit_or(Vec3::Y).dot(own) >= blend)
          .fold(Vec3::ZERO, |sum, &other| sum + facing[other])
          .unit_or(own);
        let shared = known.iter().find(|(seen, _)| {
          let apart = *seen - normal;

          apart.x.abs().max(apart.y.abs()).max(apart.z.abs()) < SAME_NORMAL
        });
        let vertex = if let Some(&(_, vertex)) = shared {
          vertex
        } else {
          self.vertices.push(paint.vertex(
            point,
            normal,
            lean(point, normal),
            along(point),
            tint(point),
          ));
          known.push((normal, index(self.vertices.len() - 1)));

          index(self.vertices.len() - 1)
        };

        self.indices.push(vertex);
      }
    }
  }
}

impl Paint {
  /// One corner at `point`, whose faces face along `normal` and which is lit by
  /// `lit`, in this paint, on a part that runs along `along` there. The colour is worked
  /// out from the faces' own normal, so leaning the way a corner takes the light leaves
  /// the paint as it was.
  fn vertex(&self, point: Vec3, normal: Vec3, lit: Vec3, along: Vec3, tint: [f64; 3]) -> Vertex {
    let along = along.unit_or(Vec3::ZERO);
    let downward = (1.0 - normal.y) / 2.0;
    let wander = if self.mottle == 0.0 {
      1.0
    } else {
      1.0 + self.mottle * scatter(point, MOTTLE_SEED)
    };
    let shade = (1.0 - self.shade * downward) * wander;
    let color = [
      self.color[0] * shade * tint[0],
      self.color[1] * shade * tint[1],
      self.color[2] * shade * tint[2],
    ];

    Vertex {
      position: [narrow(point.x), narrow(point.y), narrow(point.z)],
      normal: [narrow(lit.x), narrow(lit.y), narrow(lit.z)],
      color: color.map(narrow),
      surface: self.surface,
      wind: narrow(self.wind.weight_at(point)),
      along: [narrow(along.x), narrow(along.y), narrow(along.z)],
    }
  }
}
