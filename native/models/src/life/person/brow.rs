//! A brow: a small closed mass of hair lying on the brow ridge above each eye, thickest at
//! its inner end and tapering outward.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::{Shape, tube};

use super::head_measure::HeadMeasure;
use super::head_shape::surface_at;

/// How long a brow is, in metres: about 50 mm, from near the nose out past the eye.
const BROW_LENGTH: f64 = 0.050;

/// How tall a brow is at its inner end, in metres.
const BROW_HEIGHT: f64 = 0.0085;

/// How tall a woman's brow is at its inner end, in metres: finer than a man's.
const WOMAN_BROW_HEIGHT: f64 = 0.0065;

/// How far a woman's brow reaches, as a share of a man's.
const WOMAN_BROW_LENGTH: f64 = 0.92;

/// How far above the eye's middle a brow lies, in metres: on the brow ridge.
const BROW_ABOVE_EYE: f64 = 0.0175;

/// How far a woman's brow lies above the eye's middle, in metres: a little lower.
const WOMAN_BROW_ABOVE_EYE: f64 = 0.0155;

/// How far a brow stands off the skin, in metres.
const BROW_LIFT: f64 = 0.0015;

/// How far a brow is flattened against the skin, as a share of its round: a brow is wider
/// than it is deep.
const BROW_FLATNESS: f64 = 0.55;

/// How many stops a brow is swept along, from its inner end to its outer.
const BROW_STOPS: usize = 5;

/// How many sides a brow is cut round with up close.
const BROW_SIDES: usize = 6;

/// Where the inner end of the brow on `side` is, and where its outer end is, in metres.
#[must_use]
pub(super) fn brow_ends(measure: &HeadMeasure, side: f64, woman: bool) -> (Vec3, Vec3) {
  let above = if woman {
    WOMAN_BROW_ABOVE_EYE
  } else {
    BROW_ABOVE_EYE
  };
  let length = BROW_LENGTH * if woman { WOMAN_BROW_LENGTH } else { 1.0 };
  let middle = measure.eye_at(side);
  let inner_across = (middle.x - measure.eye_apart * 0.55) * side;
  let inner = on_skin(measure, side, inner_across, middle.y + above);
  let outer_across = inner_across + length;
  let outer = on_skin(measure, side, outer_across, middle.y + above * 0.55);

  (inner, outer)
}

/// The point on the skin at `across` metres from the middle of the face, `height` above
/// the soles, lifted by [`BROW_LIFT`] away from the head.
fn on_skin(measure: &HeadMeasure, side: f64, across: f64, height: f64) -> Vec3 {
  let azimuth = (across * side).atan2(measure.half_depth * 0.7);
  let up = ((height - measure.centre.y) / measure.half_height).clamp(-1.0, 1.0);
  let skin = surface_at(measure, azimuth, up);
  let away = (skin - measure.centre).unit_or(Vec3::Z);

  skin + away * BROW_LIFT
}

/// The brow on `side`, as one closed mass: a tapered tube laid along the brow ridge,
/// squashed against the skin.
pub(super) fn brow(detail: &Detail, measure: &HeadMeasure, side: f64, woman: bool) -> Shape {
  let (inner, outer) = brow_ends(measure, side, woman);
  let tall = if woman {
    WOMAN_BROW_HEIGHT
  } else {
    BROW_HEIGHT
  };
  let path: Vec<(Vec3, f64)> = (0..BROW_STOPS)
    .map(|stop| {
      let along = real(stop) / real(BROW_STOPS - 1);
      // Thickest at the inner end, tapering to a point outward.
      let thick = tall * 0.5 * (1.0 - along).powf(0.8).max(0.05);

      (inner.lerp(outer, along), thick)
    })
    .collect();
  let shape = tube(&path, detail.sides(BROW_SIDES).max(4));

  shape.bent(|point| squash(point, inner, outer))
}

/// Flattens a brow against the skin: its depth into the head is shrunk about the line from
/// its inner end to its outer.
fn squash(point: Vec3, inner: Vec3, outer: Vec3) -> Vec3 {
  let along = (outer - inner).unit_or(Vec3::X);
  let front = along.cross(Vec3::Y).unit_or(Vec3::Z);

  point - front * ((point - inner).dot(front) * BROW_FLATNESS)
}
