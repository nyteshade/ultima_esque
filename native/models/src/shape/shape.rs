//! A surface before it is painted: points and the triangles that join them.

use world::rng::hash_ints;

use crate::math::{Frame, Vec3};
use crate::number::{hashable, index, place};

/// A surface as bare geometry: points shared between the triangles that meet at them, so
/// that it can be moved, bent and roughened as one skin and only then lit and painted
/// into a [`crate::mesh::Mesh`]. Triangles are counter-clockwise seen from outside.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shape {
  /// Every point, in metres.
  pub points: Vec<Vec3>,
  /// Three positions in `points` per triangle.
  pub triangles: Vec<[u32; 3]>,
}

/// Positions are hashed to the nearest this many to a metre: tenths of a millimetre, so
/// two points that coincide always roughen alike.
const HASH_STEPS_PER_METRE: f64 = 10_000.0;

/// The integer hash spans 2^32 values; half of that maps it onto 0–2.
const HALF_HASH_SPAN: f64 = 2_147_483_648.0;

impl Shape {
  /// A shape with nothing in it.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Adds a point and says where it is in the list.
  pub fn point(&mut self, point: Vec3) -> u32 {
    self.points.push(point);

    index(self.points.len() - 1)
  }

  /// Adds one triangle, counter-clockwise seen from outside. A triangle naming the same
  /// point twice has no area and is left out.
  pub fn triangle(&mut self, a: u32, b: u32, c: u32) {
    if a != b && b != c && c != a {
      self.triangles.push([a, b, c]);
    }
  }

  /// Adds a four-sided face as two triangles, its corners counter-clockwise seen from
  /// outside.
  pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
    self.triangle(a, b, c);
    self.triangle(a, c, d);
  }

  /// Adds every point and triangle of `other`, where it is.
  pub fn merge(&mut self, other: &Self) {
    let first = index(self.points.len());

    self.points.extend_from_slice(&other.points);
    self.triangles.extend(
      other
        .triangles
        .iter()
        .map(|triangle| triangle.map(|corner| corner + first)),
    );
  }

  /// The shape placed by `frame`. A mirroring placement reverses the triangles so they
  /// still face out.
  #[must_use]
  pub fn placed(mut self, frame: &Frame) -> Self {
    for point in &mut self.points {
      *point = frame.point(*point);
    }

    if frame.mirrors() {
      self = self.inside_out();
    }

    self
  }

  /// The shape moved by `by` metres.
  #[must_use]
  pub fn moved(self, by: Vec3) -> Self {
    self.placed(&Frame::at(by))
  }

  /// The shape with every triangle facing the other way.
  #[must_use]
  pub fn inside_out(mut self) -> Self {
    for triangle in &mut self.triangles {
      triangle.swap(1, 2);
    }

    self
  }

  /// The shape with every point moved by `change`. Points shared by several triangles
  /// move once, so a closed shape stays closed.
  #[must_use]
  pub fn bent(mut self, change: impl Fn(Vec3) -> Vec3) -> Self {
    for point in &mut self.points {
      *point = change(*point);
    }

    self
  }

  /// The shape with every point pushed toward or away from `center` by up to `share` of
  /// its distance, each by its own amount: the chipped, lumpy look of a rock. Two shapes
  /// with different `seed`s roughen differently. The browser version's `rough` of
  /// `renderer/models/paint.js`.
  #[must_use]
  pub fn roughened(self, center: Vec3, share: f64, seed: u32) -> Self {
    self.bent(|point| center + (point - center) * (1.0 + share * scatter(point, seed)))
  }

  /// The middle of the box the shape fits in, or the origin for an empty shape.
  #[must_use]
  pub fn center(&self) -> Vec3 {
    let Some(&first) = self.points.first() else {
      return Vec3::ZERO;
    };
    let (mut low, mut high) = (first, first);

    for point in &self.points {
      low = Vec3::new(low.x.min(point.x), low.y.min(point.y), low.z.min(point.z));
      high = Vec3::new(
        high.x.max(point.x),
        high.y.max(point.y),
        high.z.max(point.z),
      );
    }

    low.lerp(high, HALFWAY)
  }

  /// The three points of each triangle. A triangle naming a point the shape does not
  /// have is left out.
  pub fn corners(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    self.triangles.iter().filter_map(|triangle| {
      let corner = |at: usize| self.points.get(place(triangle[at])).copied();

      Some([corner(0)?, corner(1)?, corner(2)?])
    })
  }
}

/// The share of the way between two corners of a box at which its middle lies.
const HALFWAY: f64 = 0.5;

/// A number from -1 to 1 that depends only on where a point is and on `seed`: the same
/// for two points that coincide.
pub(crate) fn scatter(point: Vec3, seed: u32) -> f64 {
  let step = |value: f64| world::js_number::to_int32((value * HASH_STEPS_PER_METRE).round());

  f64::from(hash_ints(&[
    step(point.x),
    step(point.y),
    step(point.z),
    hashable(seed),
  ]))
    / HALF_HASH_SPAN
    - 1.0
}
