//! The bench a piece of furniture is put together on: a model being built, the level of
//! detail it is built for, and the few moves every piece is made with.

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading};
use crate::model::{Marker, MarkerKind, Model};
use crate::shape::{Shape, bevel_block, block, lathe, tube};

use super::piece::Piece;

/// How far the edges of sawn timber and dressed stone are worn off, in metres: an eighth
/// of an inch, the arris a joiner takes off with one pass of a plane.
pub(super) const WORN_EDGE: f64 = 0.006;

/// A piece of furniture being built.
pub(super) struct Kit {
  /// What has been built so far.
  pub(super) model: Model,
  /// The level of detail being built.
  pub(super) detail: Detail,
  /// Where the next parts are put: every shape added passes through this placement.
  frame: Frame,
}

impl Kit {
  /// An empty bench for one level of detail.
  pub(super) fn new(detail: Detail) -> Self {
    Self {
      model: Model::new(),
      detail,
      frame: Frame::IDENTITY,
    }
  }

  /// True at the level that is only a stand-in for the horizon.
  pub(super) fn is_stand_in(&self) -> bool {
    self.detail.lod == Lod::Horizon
  }

  /// True when a feature `size` metres across is worth building at this level.
  pub(super) fn shows(&self, size: f64) -> bool {
    self.detail.shows(size)
  }

  /// Builds whatever `build` adds inside the placement `frame` (within the one already
  /// in force): how a small keg is laid on a counter with the builder of a barrel.
  pub(super) fn within(&mut self, frame: &Frame, build: impl FnOnce(&mut Self)) {
    let outer = self.frame;

    self.frame = frame.then(&outer);
    build(self);
    self.frame = outer;
  }

  /// Adds a closed shape to the solid part.
  pub(super) fn solid(&mut self, shape: Shape, paint: &Paint, shading: Shading) {
    self
      .model
      .solid
      .add(&shape.placed(&self.frame), paint, shading);
  }

  /// Adds an open sheet: cloth, a wisp of straw.
  pub(super) fn sheet(&mut self, shape: Shape, paint: &Paint, shading: Shading) {
    self
      .model
      .sheets
      .add(&shape.placed(&self.frame), paint, shading);
  }

  /// Adds a plain box `size` (width, height, depth) metres with the middle of its foot
  /// at `at`.
  pub(super) fn block(&mut self, paint: &Paint, size: [f64; 3], at: Vec3) {
    self.solid(
      block(size[0], size[1], size[2]).moved(at),
      paint,
      Shading::Flat,
    );
  }

  /// Adds a box with worn edges where they are near enough to be seen, a plain box
  /// otherwise: sawn timber and dressed stone.
  pub(super) fn worn(&mut self, paint: &Paint, size: [f64; 3], at: Vec3) {
    if self.shows(WORN_EDGE) {
      let shape = bevel_block(size[0], size[1], size[2], WORN_EDGE).moved(at);

      self.solid(shape, paint, Shading::Flat);
    } else {
      self.block(paint, size, at);
    }
  }

  /// Adds a box as [`Kit::worn`], first placed by `frame`: a leg that leans.
  pub(super) fn worn_placed(&mut self, paint: &Paint, size: [f64; 3], frame: &Frame) {
    let shape = if self.shows(WORN_EDGE) {
      bevel_block(size[0], size[1], size[2], WORN_EDGE)
    } else {
      block(size[0], size[1], size[2])
    };

    self.solid(shape.placed(frame), paint, Shading::Flat);
  }

  /// Adds something turned on a lathe: `profile` is (radius, height) up its outside,
  /// `near_sides` how many sides it has up close, and `at` where its axis stands.
  pub(super) fn turned(
    &mut self,
    paint: &Paint,
    profile: &[(f64, f64)],
    near_sides: usize,
    at: Vec3,
  ) {
    let shape = lathe(profile, self.detail.sides(near_sides)).moved(at);

    self.solid(shape, paint, Shading::Soft);
  }

  /// Adds a round rod from `from` to `to`, `foot` metres in radius at the first and
  /// `tip` at the second: a leg, a spear, a bracket.
  pub(super) fn rod(
    &mut self,
    paint: &Paint,
    from: Vec3,
    to: Vec3,
    radii: (f64, f64),
    near_sides: usize,
  ) {
    let shape = tube(
      &[(from, radii.0), (to, radii.1)],
      self.detail.sides(near_sides),
    );

    self.solid(shape, paint, Shading::Soft);
  }

  /// Marks a light at `at`, in the placement in force.
  pub(super) fn light(&mut self, color: [u8; 3], power: f64, at: Vec3) {
    self.mark(MarkerKind::Light { color, power }, at);
  }

  /// Marks a point at `at`, in the placement in force, facing south.
  pub(super) fn mark(&mut self, kind: MarkerKind, at: Vec3) {
    self.model.markers.push(Marker {
      kind,
      at: self.frame.point(at),
      facing: 0.0,
    });
  }

  /// Fills the whole box the piece takes up with one plain block: the stand-in for a
  /// piece that stands on the floor, seen from the horizon.
  pub(super) fn stand_in(&mut self, piece: &Piece, paint: &Paint) {
    let extent = piece.extent();

    self.block(
      paint,
      [
        extent.half_width * 2.0,
        extent.height,
        extent.half_depth * 2.0,
      ],
      Vec3::ZERO,
    );
  }

  /// The finished model, with the outline that blocks a walker if the piece has one.
  pub(super) fn finish(mut self, piece: &Piece) -> Model {
    self.model.colliders.extend(piece.collider());
    self.model
  }
}

impl Kit {
  /// Adds something turned on a lathe whose outline is written as shares: each point of
  /// `outline` is (share of `size.0`, the radius; share of `size.1`, the height).
  pub(super) fn turned_to(
    &mut self,
    paint: &Paint,
    outline: &[(f64, f64)],
    size: (f64, f64),
    near_sides: usize,
    at: Vec3,
  ) {
    let profile: Vec<(f64, f64)> = outline
      .iter()
      .map(|&(out, up)| (out * size.0, up * size.1))
      .collect();

    self.turned(paint, &profile, near_sides, at);
  }
}

impl Kit {
  /// Adds a round leg from a foot on the floor up to `top`. A leaning leg's cut end
  /// dips at one edge, so the foot is lifted by that much: the leg stands on the floor,
  /// not in it.
  pub(super) fn leg(
    &mut self,
    paint: &Paint,
    foot: Vec3,
    top: Vec3,
    radii: (f64, f64),
    near_sides: usize,
  ) {
    let lean = (top - foot).unit_or(Vec3::Y);
    let lift = radii.0 * (1.0 - lean.y * lean.y).max(0.0).sqrt();

    self.rod(paint, foot + Vec3::Y * lift, top, radii, near_sides);
  }
}
