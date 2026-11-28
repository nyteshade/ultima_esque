//! The shell of a hairstyle: a closed wall of hair standing off the skull, thin at the
//! hairline and thickest at the crown, with shallow grooves running the way the hair
//! grows. Two walls, an outer and an inner, joined by a rim at the hairline, so no edge
//! of the hair is open and nothing of its underside shows.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::hair::{HairStyle, hairline_up};
use super::head_measure::HeadMeasure;
use super::head_shape::surface_at;

/// How far round the head the shell of a hair is split up close: enough that the hairline
/// follows the curve of the brow, the ear and the nape without looking cut.
const NEAR_SEGMENTS: usize = 30;

/// How many steps a shell takes from the hairline to the crown up close: enough to carry
/// the grooves over the head and to swell at the crown.
const NEAR_RINGS: usize = 18;

/// How many steps a far-off shell takes from the hairline to the crown: the outline only.
const FAR_RINGS: usize = 3;

/// How far round the head the stand-in of a head on the horizon is split: enough for a
/// cap a few pixels across, inside the horizon's own small budget.
const HORIZON_SEGMENTS: usize = 6;

/// How many steps the stand-in of a head on the horizon takes from the hairline to the
/// crown: one, which leaves a cap of six triangles a side.
const HORIZON_RINGS: usize = 1;

/// How far the hair stands off the skull at the hairline, in metres: about as thick as a
/// brush cut. The shell's own inner wall is [`INNER_LIFT`] off the skull, so the rim is
/// this much less that.
const LIFT_AT_HAIRLINE: f64 = 0.008;

/// How far the hair stands off the skull at the crown, in metres: a full head of hair.
const LIFT_AT_CROWN: f64 = 0.017;

/// How far the inner wall of the shell stands off the skull, in metres: two, so that no
/// corner of it can be taken for the skin or sink into it, even where the skull turns
/// sharply under the brim of the hair.
const INNER_LIFT: f64 = 0.002;

/// How deep the ridges of the grooves stand above the hair between them, in metres: two,
/// which reads as strands at arm's length and is under a tenth of the hair's thickness.
const GROOVE_DEPTH: f64 = 0.002;

/// How far up the head the grooves fade in above the hairline, as a share of the half
/// height: the hairline itself is left smooth, where the eye sees the edge.
const GROOVE_FADE: f64 = 0.12;

/// The wavelengths of the grooves round the head, in whole turns of the head each: a
/// head of hair has about fifteen strands across it, with a second shorter wave breaking
/// them up so no two grooves are alike.
const GROOVE_TURNS: [f64; 2] = [5.0, 8.0];

/// The first wave of the grooves carries this share of the groove's depth; the second
/// carries the rest.
const GROOVE_MIX: f64 = 0.65;

/// The shell of one head's hair in `style`: a closed wall over the scalp, from the
/// hairline to the crown, with the inner wall under it and a rim joining the two.
#[must_use]
pub(super) fn shell(measure: &HeadMeasure, style: HairStyle, detail: &Detail) -> Shape {
  let segments = if detail.lod == Lod::Horizon {
    HORIZON_SEGMENTS
  } else {
    detail.sides(NEAR_SEGMENTS)
  };
  let rings = match detail.lod {
    Lod::Horizon => HORIZON_RINGS,
    Lod::Far => FAR_RINGS,
    _ => detail.bands(NEAR_RINGS),
  };
  let mut shape = Shape::new();
  let mut outer: Vec<Vec<u32>> = Vec::with_capacity(rings);
  let mut inner: Vec<Vec<u32>> = Vec::with_capacity(rings);

  for ring in 0..rings {
    let along = real(ring) / real(rings);
    let row = |shape: &mut Shape, inside: bool| {
      (0..segments)
        .map(|segment| {
          let azimuth = TAU * real(segment) / real(segments);

          shape.point(scalp_point(measure, style, azimuth, along, inside))
        })
        .collect::<Vec<u32>>()
    };

    outer.push(row(&mut shape, false));
    inner.push(row(&mut shape, true));
  }

  // The walls come to a point at the crown: one point each, so no triangle there is flat.
  let outer_crown = shape.point(scalp_point(measure, style, 0.0, 1.0, false));
  let inner_crown = shape.point(scalp_point(measure, style, 0.0, 1.0, true));
  let next = |segment: usize| (segment + 1) % segments;

  // The outer wall, facing out, and the inner wall, facing the skull.
  for ring in 0..rings.saturating_sub(1) {
    for segment in 0..segments {
      let (here, after) = (next(segment), segment);
      shape.quad(
        outer[ring][after],
        outer[ring][here],
        outer[ring + 1][here],
        outer[ring + 1][after],
      );
      shape.quad(
        inner[ring][here],
        inner[ring][after],
        inner[ring + 1][after],
        inner[ring + 1][here],
      );
    }
  }

  for segment in 0..segments {
    let after = next(segment);

    shape.triangle(
      outer[rings - 1][segment],
      outer[rings - 1][after],
      outer_crown,
    );
    shape.triangle(
      inner[rings - 1][after],
      inner[rings - 1][segment],
      inner_crown,
    );
    // The rim at the hairline, facing down the head: the two walls meet along it.
    shape.quad(
      inner[0][segment],
      inner[0][after],
      outer[0][after],
      outer[0][segment],
    );
  }

  shape
}

/// Where the wall of a shell is at `azimuth` round from the face and `along` of the way
/// from the hairline to the crown: on the skull, lifted off it, with the ridges of the
/// grooves standing proud of the hair between them. `inside` asks for the wall that lies
/// against the skull instead.
fn scalp_point(
  measure: &HeadMeasure,
  style: HairStyle,
  azimuth: f64,
  along: f64,
  inside: bool,
) -> Vec3 {
  let hairline = hairline_up(style, azimuth);
  let up = hairline + (1.0 - hairline) * along;
  let skin = surface_at(measure, azimuth, up);
  let away = (skin - measure.centre).unit_or(Vec3::Y);

  if inside {
    return skin + away * INNER_LIFT;
  }

  let base = LIFT_AT_HAIRLINE + (LIFT_AT_CROWN - LIFT_AT_HAIRLINE) * along;
  // The grooves are read from where the hair would lie without them, which is a
  // millimetre or two from where it lies with them: near enough that a ridge is a ridge.
  let ridge = groove_at(measure, style, skin + away * base);

  skin + away * (base + GROOVE_DEPTH * ridge)
}

/// How high the hair stands at `point`, as a share of [`GROOVE_DEPTH`]: 0 in a groove, 1
/// on a ridge. It is a sum of two waves across the way the hair grows, so the ridges run
/// back from the hairline and down from the crown as strands do, and it fades to nothing
/// at the hairline so the edge of the hair stays a clean curve.
#[must_use]
pub(super) fn groove_at(measure: &HeadMeasure, style: HairStyle, point: Vec3) -> f64 {
  let offset = point - measure.centre;
  // Round from the face, as `surface_at` means it. Any even function of the two flat
  // measures will do here: the grooves are a pattern of waves, not a place.
  let azimuth = offset.x.atan2(offset.z).rem_euclid(TAU);
  let up = (offset.y / measure.half_height).clamp(-1.0, 1.0);
  let fade = ((up - hairline_up(style, azimuth)) / GROOVE_FADE).clamp(0.0, 1.0);

  if fade <= 0.0 {
    return 0.0;
  }

  // Two waves of different lengths, each a whole number of turns round the head, so the
  // pattern closes where the head does.
  let first = (GROOVE_TURNS[0] * azimuth).sin();
  let second = (GROOVE_TURNS[1] * azimuth + GROOVE_STAGGER).sin();
  let wave = GROOVE_MIX * first + (1.0 - GROOVE_MIX) * second;
  // A share from 0 to 1, rounded at both ends so the ridges are not flutes.
  let ridge = (0.5 + 0.5 * wave).clamp(0.0, 1.0);

  fade * ridge
}

/// How far the second wave of grooves is out of step with the first, in radians: a third
/// of a turn, so the two never line up into a coarser pattern.
const GROOVE_STAGGER: f64 = 2.1;
