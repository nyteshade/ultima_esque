//! The small set of moves every landmark and yard model is put together with.

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::Surface;
use crate::mesh::{Paint, Shading};
use crate::model::{Collider, Marker, MarkerKind, Model};
use crate::shape::{Shape, block, frustum, lump, prism, tube};

use super::palette::{ROCK_SHADE, STONE_MOTTLE};

/// How nearly upright a beam must run, as the share of its length that is height, before
/// its cross-section is squared to the south instead of to the sky: past this the sky is
/// too close to the beam's own direction to square anything to.
const NEARLY_UPRIGHT: f64 = 0.9;

/// How deeply a rock's surface is chipped, as a share of how lumpy it is: a quarter
/// gives a boulder with 0.2 of lump facets a twentieth of its radius deep, which catch
/// the light as broken stone does.
const CHIPPING: f64 = 0.25;

/// Sides of a thin rod up close: a rope, a straw, a spoke. Under a few centimetres
/// across nothing is ever seen rounder than a hexagon.
pub(crate) const THIN_SIDES: usize = 6;

/// Sides of a hand-sized round thing up close: a bucket, a hub, a chopping block.
pub(crate) const ROUND_SIDES: usize = 12;

/// A model being put together at one level of detail.
pub(crate) struct Kit {
  /// What has been built so far.
  model: Model,
  /// The level being built.
  detail: Detail,
}

impl Kit {
  /// An empty model to be built at `detail`.
  pub(crate) fn new(detail: Detail) -> Self {
    Self {
      model: Model::new(),
      detail,
    }
  }

  /// The level being built.
  pub(crate) fn detail(&self) -> Detail {
    self.detail
  }

  /// How many sides to give something round that has `near` up close.
  pub(crate) fn sides(&self, near: usize) -> usize {
    self.detail.sides(near)
  }

  /// True when a feature `size` metres across is worth building at this level.
  pub(crate) fn shows(&self, size: f64) -> bool {
    self.detail.shows(size)
  }

  /// True at the level that is a stand-in for the horizon.
  pub(crate) fn is_horizon(&self) -> bool {
    self.detail.lod == Lod::Horizon
  }

  /// True at the two nearer levels, where separate small parts are worth building.
  pub(crate) fn is_close(&self) -> bool {
    matches!(self.detail.lod, Lod::Near | Lod::Middle)
  }

  /// Adds a closed shape to the solid part of the model.
  pub(crate) fn add(&mut self, shape: &Shape, paint: &Paint, shading: Shading) {
    self.model.solid.add(shape, paint, shading);
  }

  /// Adds an open sheet (cloth, a leaf) to the two-sided part of the model.
  pub(crate) fn sheet(&mut self, shape: &Shape, paint: &Paint) {
    self.model.sheets.add(shape, paint, Shading::Flat);
  }

  /// Adds a box `size` (width, height, depth) with the middle of its underside at `base`.
  pub(crate) fn boxed(&mut self, size: [f64; 3], base: Vec3, paint: &Paint) {
    self.add(
      &block(size[0], size[1], size[2]).moved(base),
      paint,
      Shading::Flat,
    );
  }

  /// Adds a box `size` with the middle of its underside at `base`, turned by `turn`
  /// radians about the vertical through that point.
  pub(crate) fn turned_box(&mut self, size: [f64; 3], base: Vec3, turn: f64, paint: &Paint) {
    let frame = Frame::IDENTITY.turned_y(turn).moved(base);

    self.add(
      &block(size[0], size[1], size[2]).placed(&frame),
      paint,
      Shading::Flat,
    );
  }

  /// Adds a straight timber from `from` to `to`, `width` across and `thickness` the
  /// other way (up, for a timber that lies; north–south, for one that stands).
  pub(crate) fn beam(&mut self, from: Vec3, to: Vec3, width: f64, thickness: f64, paint: &Paint) {
    let run = to - from;
    let upright = run.y.abs() > run.length() * NEARLY_UPRIGHT;
    let (w, t) = (width / 2.0, thickness / 2.0);
    let shape = prism(
      &[(-w, -t), (w, -t), (w, t), (-w, t)],
      from,
      to,
      if upright { Vec3::Z } else { Vec3::Y },
    );

    self.add(&shape, paint, Shading::Flat);
  }

  /// Adds a round rod from `from` to `to`, tapering from one radius to the other, with
  /// `near` sides up close.
  pub(crate) fn rod(&mut self, from: (Vec3, f64), to: (Vec3, f64), near: usize, paint: &Paint) {
    self.add(&tube(&[from, to], self.sides(near)), paint, Shading::Soft);
  }

  /// Adds an upright tapering drum standing with the middle of its foot at `base`.
  pub(crate) fn drum(
    &mut self,
    radii: (f64, f64),
    height: f64,
    base: Vec3,
    near: usize,
    paint: &Paint,
  ) {
    let shape = frustum(radii.0, radii.1, height, self.sides(near)).moved(base);

    self.add(&shape, paint, Shading::Soft);
  }

  /// Adds a weathered rock: a lump of `radius` metres cut `near_cuts` times up close and
  /// pushed out of round by `lumpiness` and chipped, then stretched and stood by `frame`.
  pub(crate) fn rock(
    &mut self,
    radius: f64,
    near_cuts: u32,
    lumpiness: f64,
    seed: u32,
    frame: &Frame,
    paint: &Paint,
  ) {
    let shape = lump(radius, self.detail.cuts(near_cuts), lumpiness, seed)
      .roughened(Vec3::ZERO, lumpiness * CHIPPING, seed)
      .placed(frame);

    self.add(&shape, paint, Shading::Soft);
  }

  /// Marks where the model is solid to a walker.
  pub(crate) fn collide(&mut self, collider: Collider) {
    self.model.colliders.push(collider);
  }

  /// Marks a point of the model facing south.
  pub(crate) fn mark(&mut self, kind: MarkerKind, at: Vec3) {
    self.model.markers.push(Marker {
      kind,
      at,
      facing: 0.0,
    });
  }

  /// The finished model.
  pub(crate) fn finish(self) -> Model {
    self.model
  }
}

/// The paint of natural rock of a colour: mottled, and darker underneath.
pub(crate) fn rock_paint(srgb: [u8; 3]) -> Paint {
  Paint::new(srgb, Surface::Stone)
    .mottled(STONE_MOTTLE)
    .shaded(ROCK_SHADE)
}
