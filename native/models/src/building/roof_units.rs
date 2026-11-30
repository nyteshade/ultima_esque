//! Laying a roof's covering piece by piece: tiles, slates, shakes and flags in courses.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::number::{index, real, whole};
use crate::shape::Shape;

use super::lay::{Face, Tones, fine_share, outward, vary};
use super::materials::laid_block;
use super::roofing::RoofUnit;

/// How far the tails of the lowest course hang past the eaves' edge, in metres: an inch
/// and a half, to drip clear.
const EAVES_DRIP: f64 = 0.04;

/// The gap between two pieces in a course, in metres: tiles and slates are laid a
/// finger's thickness apart so that they can move.
const SIDE_GAP: f64 = 0.004;

/// How far the bed of a piece's tail lies below the sheet, in metres. The deck the
/// pieces lie on is this far under the sheet, so the pieces' heads stand clear of it and
/// no light shows under a tail where a round deck is made of flat faces.
pub(super) const BEDDING: f64 = 0.025;

/// How much thicker than its fellows the tail of a piece may stand, as a share of its
/// thickness: hand-made tiles are cambered and never lie quite flat.
const LIFT_SHARE: f64 = 0.6;

/// How much darker and lighter than its paint a piece may be, as factors: a roof of
/// fired clay or split stone is never one colour.
pub(super) const UNIT_TONES: (f64, f64) = (0.8, 1.12);

/// The least share of a piece's width a cut piece at the end of a course may have; a
/// narrower one joins its neighbour, as a tiler uses a tile-and-a-half.
const LEAST_CUT: f64 = 0.4;

/// Mixed into the seed for a piece's tone, so it does not follow its lift.
const TONE_PLACE: usize = 7_919;

/// One slope of a roof as something to lay a covering on.
pub(super) struct RoofSlope<'a> {
  /// The sheet: along the eaves, up the slope from the eaves' edge, out of the deck.
  pub(super) face: Face<'a>,
  /// How far up the slope the covering goes, in metres.
  pub(super) length: f64,
  /// Where a course at a height up the slope starts and ends, in the sheet's own
  /// measure along the eaves.
  pub(super) run: &'a dyn Fn(f64) -> (f64, f64),
  /// How many of the sheet's units along the eaves make a metre at a height up the
  /// slope: 1 on a flat slope; on a cone, whose sheet is measured in radians, one over
  /// the radius there.
  pub(super) per_metre: &'a dyn Fn(f64) -> f64,
  /// The way up the slope at a point of it: the way a shingle's or a board's grain runs.
  pub(super) up_slope: &'a dyn Fn(Vec3) -> Vec3,
}

/// One piece as a wedge lying on the sheet: thick at its tail, thinning to an edge at its
/// head, where the piece above covers it. Its bed is [`BEDDING`] under the sheet at the
/// tail. Cut into `lengths` along itself (at least one), it is cambered: hand-made tiles
/// rise in the middle of their length.
fn wedge(
  face: &Face,
  along: (f64, f64),
  heads: (f64, f64),
  up: (f64, f64),
  thick: f64,
  lengths: usize,
) -> Shape {
  let mut shape = Shape::new();
  let lengths = lengths.max(1);

  for cut in 0..lengths {
    let share = real(cut) / real(lengths);
    let at = up.0 + (up.1 - up.0) * share;
    let (left, right) = (
      along.0 + (heads.0 - along.0) * share,
      along.1 + (heads.1 - along.1) * share,
    );
    let camber = thick * CAMBER_SHARE * (share * std::f64::consts::PI).sin();

    for (side, out) in [
      (left, -BEDDING * (1.0 - share)),
      (right, -BEDDING * (1.0 - share)),
      (right, thick * (1.0 - share) + camber),
      (left, thick * (1.0 - share) + camber),
    ] {
      shape.point(face.at(side, at, out));
    }
  }

  let head = index(lengths * 4);

  shape.point(face.at(heads.0, up.1, 0.0));
  shape.point(face.at(heads.1, up.1, 0.0));
  shape.quad(0, 1, 2, 3);

  for cut in 0..lengths {
    let near = index(cut * 4);

    if cut + 1 < lengths {
      for corner in 0..4 {
        let next = (corner + 1) % 4;

        shape.quad(
          near + corner,
          near + 4 + corner,
          near + 4 + next,
          near + next,
        );
      }
    } else {
      // The last length closes to the head's edge: bed and top as four-sided faces,
      // the two sides as triangles.
      shape.quad(near, head, head + 1, near + 1);
      shape.quad(near + 2, head + 1, head, near + 3);
      shape.triangle(near + 1, head + 1, near + 2);
      shape.triangle(near + 3, head, near);
    }
  }

  outward(shape)
}

/// How far a cambered piece rises in the middle of its length, as a share of its
/// thickness: hand-made clay tiles are hogged by about a third of an inch in ten.
const CAMBER_SHARE: f64 = 0.6;

/// How many lengths a piece built finely is cut into, to show its camber.
const FINE_LENGTHS: usize = 2;

/// Lays `unit`s on a slope in courses from the eaves up, every other course shifted half
/// a piece so that no joint lies over another, each piece with its own lift and tone,
/// and paints them into `mesh`.
pub(super) fn lay_units(
  mesh: &mut Mesh,
  slope: &RoofSlope,
  unit: &RoofUnit,
  paint: &Paint,
  seed: u32,
  detail: Detail,
) {
  let fine = fine_share(detail);
  let mut tones = Tones::new(UNIT_TONES);
  let courses = whole(((slope.length + EAVES_DRIP) / unit.gauge).ceil()).max(1);

  for course in 0..courses {
    let tail = real(course) * unit.gauge - EAVES_DRIP;
    let head = (tail + unit.gauge).min(slope.length);
    let (scale, head_scale) = ((slope.per_metre)(tail.max(0.0)), (slope.per_metre)(head));
    let (from, to) = (slope.run)(tail.max(0.0));
    let (head_from, head_to) = (slope.run)(head);
    // A place along the tail carried to the same share of the way along the head.
    let over = |at: f64| head_from + (at - from) / (to - from) * (head_to - head_from);
    let gap = SIDE_GAP / 2.0;
    let mut at = from;
    let mut place = 0;

    if head - tail < unit.thickness || to - from <= 0.0 {
      continue;
    }

    while at < to {
      let chance = vary(seed, course, place);
      let bond = if place == 0 && course % 2 == 1 {
        0.5
      } else {
        1.0
      };
      let width = unit.width * bond * (1.0 + unit.wander * (chance * 2.0 - 1.0)) * scale;
      let mut next = at + width;

      if to - next < unit.width * LEAST_CUT * scale {
        next = to;
      }

      let thick = unit.thickness * (1.0 + LIFT_SHARE * vary(seed, place, course));
      let (left, right) = (at + gap * scale, next - gap * scale);
      let piece = wedge(
        &slope.face,
        (left, right),
        (over(at) + gap * head_scale, over(next) - gap * head_scale),
        (tail, head),
        thick,
        if vary(seed, place + TONE_PLACE, course) < fine {
          FINE_LENGTHS
        } else {
          1
        },
      );

      tones.put(&piece, vary(seed, course + TONE_PLACE, place));
      at = next;
      place += 1;
    }
  }

  tones.paint_along(mesh, &laid_block(paint), Shading::Flat, slope.up_slope);
}
