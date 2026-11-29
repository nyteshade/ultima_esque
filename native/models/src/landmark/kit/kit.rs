//! The small set of moves every landmark and yard model is put together with.

use std::f64::consts::PI;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::Surface;
use crate::mesh::{Paint, Shading};
use crate::model::{Collider, Marker, MarkerKind, Model};
use crate::shape::{Shape, block, frustum, lathe, tube};

use super::timber::grained;

/// The fewest sides a rod is given. A triangle or a square is half again as wide seen
/// across a corner as across a face, so a rail would thicken or thin with the way it
/// happened to be turned; a pentagon's width changes by a twentieth.
const ROD_SIDES: usize = 5;

/// Sides of a thin rod up close: a rope, a straw, a spoke. Under a few centimetres
/// across nothing is ever seen rounder than a hexagon.
pub(crate) const THIN_SIDES: usize = 6;

/// Sides of a hand-sized round thing up close: a bucket, a hub, a chopping block.
pub(crate) const ROUND_SIDES: usize = 12;

/// A model being put together at one level of detail.
pub(crate) struct Kit {
  /// What has been built so far.
  pub(super) model: Model,
  /// The level being built.
  detail: Detail,
  /// Where what is added next is carried to, when a part is built in its own space.
  frame: Option<Frame>,
}

impl Kit {
  /// An empty model to be built at `detail`.
  pub(crate) fn new(detail: Detail) -> Self {
    Self {
      model: Model::new(),
      detail,
      frame: None,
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

  /// How many sides to give the round section of a rod, a post or a ring that has
  /// `near` up close: never fewer than a rod's, and never a count that leaves it wider
  /// one way than the other (see [`evenly_wide`]), but on the horizon.
  pub(crate) fn round_sides(&self, near: usize) -> usize {
    // On the horizon, where only a thing's colour is seen, a round may be a triangle.
    if self.is_horizon() {
      return self.sides(near);
    }

    evenly_wide(self.sides(near).max(ROD_SIDES))
  }

  /// How many bands to cut something into along its length that has `near` up close.
  pub(crate) fn bands(&self, near: usize) -> usize {
    self.detail.bands(near)
  }

  /// How many times coarser than its own level this rung is built: 1, or 2 for the
  /// rung halfway to the next level. Things of a fixed real size (stones, shingles,
  /// flags) are cut larger by its square root, so that there are half as many.
  pub(crate) fn coarser(&self) -> f64 {
    self.detail.coarser
  }

  /// How many times larger to make each scattered thing than it is up close.
  pub(crate) fn spread(&self) -> f64 {
    self.detail.spread()
  }

  /// True at the level seen from arm's length and at the coarser rung of it, where worn
  /// edges and joints are built (their budgets, from this kit, already allow for the
  /// rung).
  pub(crate) fn is_near(&self) -> bool {
    self.detail.lod == Lod::Near
  }

  /// Adds a closed shape built about the origin, placed by `frame`.
  pub(crate) fn place(&mut self, shape: Shape, frame: &Frame, paint: &Paint, shading: Shading) {
    self.add(
      &shape.placed(frame),
      &paint.along(frame.direction(paint.along)),
      shading,
    );
  }

  /// The size to cut a surface's relief to when it is cut to `near` metres up close:
  /// four times coarser at each level, and finer as the quality rises (by its square
  /// root, since a face is cut both ways).
  pub(crate) fn grain(&self, near: f64) -> f64 {
    near * self.detail.spread() / self.detail.quality.sqrt()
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

  /// From now on, everything added is built in a space of its own and carried into the
  /// model by `frame`: a wheel built lying flat and stood up, a cart's body built level
  /// and tipped. Colliders and markers are not carried: they are given in the model's
  /// space.
  pub(crate) fn within(&mut self, frame: Frame) {
    self.frame = Some(frame);
  }

  /// From now on, everything added is built in the model's own space again.
  pub(crate) fn outside(&mut self) {
    self.frame = None;
  }

  /// Adds a closed shape to the solid part of the model.
  pub(crate) fn add(&mut self, shape: &Shape, paint: &Paint, shading: Shading) {
    let (shape, paint) = self.carried(shape, paint);

    self.model.solid.add(&shape, &paint, shading);
  }

  /// Adds an open sheet (cloth, a leaf) to the two-sided part of the model.
  pub(crate) fn sheet(&mut self, shape: &Shape, paint: &Paint) {
    self.sheet_shaded(shape, paint, Shading::Flat);
  }

  /// Adds an open sheet lit as `shading` says: [`Shading::Soft`] for cloth that hangs in
  /// folds.
  pub(crate) fn sheet_shaded(&mut self, shape: &Shape, paint: &Paint, shading: Shading) {
    let (shape, paint) = self.carried(shape, paint);

    self.model.sheets.add(&shape, &paint, shading);
  }

  /// Adds a ring of wood (a seat round a tree, a wheel's rim) built round the vertical
  /// axis of the space it is built in: its grain runs round the ring, as the boards or
  /// felloes it is made of are laid.
  pub(crate) fn add_round(&mut self, shape: &Shape, paint: &Paint, shading: Shading) {
    let (centre, axis) = match &self.frame {
      Some(frame) => (frame.origin, frame.direction(Vec3::Y)),
      None => (Vec3::ZERO, Vec3::Y),
    };
    let shape = match &self.frame {
      Some(frame) => shape.clone().placed(frame),
      None => shape.clone(),
    };

    self.model.solid.add_along(&shape, paint, shading, |point| {
      axis.cross(point - centre).unit_or(Vec3::ZERO)
    });
  }

  /// `shape` and `paint` carried into the model's space by the current frame, if any.
  /// A part of wood or bark whose paint does not say which way its grain runs is
  /// grained along its longest side, as a board, a plank, a post or a stave is: grain
  /// runs the length of the stuff a part is cut from. (A part that bends is added with
  /// its grain set point by point, by `Mesh::add_along`, and does not come here.)
  fn carried(&self, shape: &Shape, paint: &Paint) -> (Shape, Paint) {
    let shape = match &self.frame {
      Some(frame) => shape.clone().placed(frame),
      None => shape.clone(),
    };
    let along = match &self.frame {
      Some(frame) => frame.direction(paint.along),
      None => paint.along,
    };
    let along = if along == Vec3::ZERO && matches!(paint.surface, Surface::Wood | Surface::Bark) {
      longest_side(&shape)
    } else {
      along
    };

    (shape, paint.along(along))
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

  /// Adds a round rod from `from` to `to`, tapering from one radius to the other, with
  /// `near` sides up close.
  pub(crate) fn rod(&mut self, from: (Vec3, f64), to: (Vec3, f64), near: usize, paint: &Paint) {
    let sides = self.round_sides(near);
    let fuller = full_width(sides);

    // Lit round however few its sides: a rod of seven sides turns more at each edge
    // than a soft edge blends, and would light as a prism of flats one level and as
    // a round the next.
    self.add(
      &tube(&[(from.0, from.1 * fuller), (to.0, to.1 * fuller)], sides),
      &grained(paint, to.0 - from.0),
      Shading::Round,
    );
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
    let sides = self.round_sides(near);
    let fuller = full_width(sides);
    let shape = frustum(radii.0 * fuller, radii.1 * fuller, height, sides).moved(base);

    // Lit round however few its sides, as a rod is.
    self.add(&shape, &grained(paint, Vec3::Y), Shading::Round);
  }

  /// A turned shape whose profile is (radius, height) and which has `near` sides up
  /// close, drawn a little larger where it has few sides so that it stays as wide as
  /// the round thing it stands for, and never with fewer sides than a rod, so that it
  /// is not a square post half again as wide one way as the other.
  pub(crate) fn turned(&self, profile: &[(f64, f64)], near: usize) -> Shape {
    let sides = self.round_sides(near);
    let fuller = full_width(sides);
    let wider: Vec<(f64, f64)> = profile
      .iter()
      .map(|&(out, up)| (out * fuller, up))
      .collect();

    lathe(&wider, sides)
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

/// How much larger to draw a round thing of `sides` flat sides so that it is as wide,
/// seen from all round, as the circle it stands for: a polygon's mean width is its
/// perimeter over pi, so a triangle drawn inside a circle is a fifth too thin and a
/// rod cut to three sides would thin out where the levels change.
pub(crate) fn full_width(sides: usize) -> f64 {
  let sides = crate::number::real(sides.max(3));

  PI / (sides * (PI / sides).sin())
}

/// The axis along which `shape` is longest, as a unit vector: x, y or z.
fn longest_side(shape: &Shape) -> Vec3 {
  let spans = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| {
    let (low, high) = shape
      .points
      .iter()
      .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), point| {
        (low.min(point.dot(axis)), high.max(point.dot(axis)))
      });

    (high - low, axis)
  });

  spans
    .into_iter()
    .fold((f64::NEG_INFINITY, Vec3::Y), |best, span| {
      if span.0 > best.0 { span } else { best }
    })
    .1
}

/// `sides`, or one more where it is two more than a multiple of four (six, ten,
/// fourteen): such a round has a corner on one side and a flat on the side a quarter
/// turn round, and is a seventh wider seen from the one than from the other, so that a
/// post or a rail would swell or thin with the way it is looked at. Any other count is
/// as wide both ways, or within a fortieth.
fn evenly_wide(sides: usize) -> usize {
  if sides % 4 == 2 { sides + 1 } else { sides }
}
