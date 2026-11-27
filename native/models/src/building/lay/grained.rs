//! Timbers gathered by the way each runs, so that every one is painted with its grain
//! along its own length.

use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::shape::Shape;

/// How close two directions must be, in each part, to be one direction.
const SAME_WAY: f64 = 1e-9;

/// Timbers gathered by the direction each runs in: posts, beams, braces, boards.
#[derive(Default)]
pub(in super::super) struct Grained {
  /// The timbers that run each way, merged into one shape per direction.
  ways: Vec<(Vec3, Shape)>,
}

impl Grained {
  /// An empty gathering.
  pub(in super::super) fn new() -> Self {
    Self::default()
  }

  /// Adds a timber that runs along `way` (any length; its direction is what counts).
  pub(in super::super) fn put(&mut self, timber: &Shape, way: Vec3) {
    let way = way.unit_or(Vec3::ZERO);
    let same = |other: Vec3| {
      let apart = other - way;

      apart.x.abs() < SAME_WAY && apart.y.abs() < SAME_WAY && apart.z.abs() < SAME_WAY
    };

    match self.ways.iter_mut().find(|(other, _)| same(*other)) {
      Some((_, shape)) => shape.merge(timber),
      None => self.ways.push((way, timber.clone())),
    }
  }

  /// Paints every timber into `mesh` with `paint`, each with its grain along its way.
  pub(in super::super) fn paint(&self, mesh: &mut Mesh, paint: &Paint, shading: Shading) {
    for (way, shape) in &self.ways {
      mesh.add(shape, &paint.along(*way), shading);
    }
  }
}
