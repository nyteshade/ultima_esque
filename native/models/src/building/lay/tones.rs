//! Pieces sorted by how light or dark each is, so that a wall of stones or a roof of
//! tiles is painted in a handful of passes.

use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::number::{real, whole};
use crate::shape::Shape;

/// How many tones pieces are sorted into: seven steps between the darkest and the
/// lightest is more than the eye counts in a wall, and keeps painting to seven passes.
const TONES: usize = 7;

/// Laid pieces gathered by tone: each piece is given a chance from 0 to 1 and lands in
/// one of a few tones between the darkest and the lightest.
pub(in super::super) struct Tones {
  /// The pieces of each tone, darkest first, merged into one shape.
  shapes: Vec<Shape>,
  /// How much darker than its paint the darkest piece is and how much lighter the
  /// lightest, as factors.
  range: (f64, f64),
}

impl Tones {
  /// An empty gathering whose pieces will range from `range.0` to `range.1` times their
  /// paint's colour.
  pub(in super::super) fn new(range: (f64, f64)) -> Self {
    Self {
      shapes: vec![Shape::new(); TONES],
      range,
    }
  }

  /// Adds a piece whose tone is `chance` of the way from the darkest to the lightest.
  pub(in super::super) fn put(&mut self, piece: &Shape, chance: f64) {
    let at = whole(chance * real(TONES)).min(TONES - 1);

    self.shapes[at].merge(piece);
  }

  /// Paints every piece into `mesh` with `paint`, each in its own tone.
  pub(in super::super) fn paint(&self, mesh: &mut Mesh, paint: &Paint, shading: Shading) {
    for (at, shape) in self.shapes.iter().enumerate() {
      let share = (real(at) + 0.5) / real(TONES);
      let tone = self.range.0 + (self.range.1 - self.range.0) * share;

      mesh.add(shape, &paint.toned(tone), shading);
    }
  }

  /// As [`Tones::paint`], each piece grained the way `along` says it runs at each of its
  /// points: a shingle up the slope of a cone, which turns as it goes round.
  pub(in super::super) fn paint_along(
    &self,
    mesh: &mut Mesh,
    paint: &Paint,
    shading: Shading,
    along: impl Fn(Vec3) -> Vec3,
  ) {
    for (at, shape) in self.shapes.iter().enumerate() {
      let share = (real(at) + 0.5) / real(TONES);
      let tone = self.range.0 + (self.range.1 - self.range.0) * share;

      mesh.add_along(shape, &paint.toned(tone), shading, &along);
    }
  }
}
