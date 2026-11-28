//! An eye in its socket, with the lids that make the opening: a white ball whose front
//! stands a millimetre and a half proud of the skin, an iris and a pupil on it, and a thin
//! band of skin over and under the ball, held off it, with a dark lash line and a crease.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::super::sculpt::NEAR_CUTS;
use super::super::sculpt::egg;
use super::head_measure::HeadMeasure;
use super::head_shape::surface_at;

/// The eyeball's radius, in metres: a grown eye is 24 mm across.
pub(super) const EYE_RADIUS: f64 = 0.012;

/// How far in front of the skin at the eye the front of the ball stands, in metres: a
/// millimetre and a half, so the white shows through the opening and no more.
const EYE_PROUD: f64 = 0.0015;

/// The iris's radius, in metres: 11.5 mm across, which is a grown iris.
const IRIS_RADIUS: f64 = 0.00575;

/// How far the iris's front reaches past the ball's, in metres: enough that it is not
/// lost in the ball's own curve.
const IRIS_PROUD: f64 = 0.0004;

/// The pupil's radius, in metres: 4 mm across.
const PUPIL_RADIUS: f64 = 0.002;

/// The opening between the lids, half its width, in metres: 28 mm across.
const OPENING_HALF_WIDE: f64 = 0.014;

/// The opening's height above the eye's middle, in metres: the upper lid comes down this
/// far over the ball.
const OPENING_ABOVE: f64 = 0.005;

/// The opening's height below the eye's middle, in metres.
const OPENING_BELOW: f64 = 0.005;

/// How far the lids stand off the ball, in metres.
const LID_LIFT: f64 = 0.0012;

/// How far the lids reach from the opening: up over the ball and down under it, in
/// radians. The far edge then lies inside the skin of the socket, so no seam shows.
const LID_SPAN: f64 = 0.62;

/// How near the top of the ball a lid stops, in radians from the front: past it the lid
/// would cross the ball's own top.
const LID_LIMIT: f64 = 1.30;

/// How many rows a lid is cut into from its edge outward.
const LID_ROWS: usize = 4;

/// How many columns a lid is cut into across the eye.
const LID_COLUMNS: usize = 14;

/// The white of an eye, as sRGB bytes: an off-white, a little warm.
const EYE_WHITE: [u8; 3] = [0xe8, 0xe2, 0xd8];

/// The pupil, as sRGB bytes: near black.
const PUPIL: [u8; 3] = [0x14, 0x12, 0x10];

/// The iris is painted white and takes the person's eye colour from the eye dye.
const IRIS_WHITE: [f64; 3] = [1.0, 1.0, 1.0];

/// Where an eye sits in its socket, and how big the opening between its lids is: what the
/// builder places the ball and the lids by, and what a test measures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeFit {
  /// The middle of the eyeball, in metres in the figure's own space.
  pub centre: Vec3,
  /// The eyeball's radius, in metres.
  pub radius: f64,
  /// The skin of the socket at the eye, in metres: the middle of the eyeball is this far
  /// behind the front of the ball, less [`EYE_PROUD`].
  pub skin: Vec3,
  /// The opening's width across, in metres.
  pub opening_width: f64,
  /// The opening's height, in metres.
  pub opening_height: f64,
}

impl EyeFit {
  /// The front of the eyeball, in metres: the point of it nearest the world.
  #[must_use]
  pub fn front(&self) -> Vec3 {
    self.centre + Vec3::new(0.0, 0.0, self.radius)
  }

  /// The back of the eyeball, in metres: it must lie inside the skull.
  #[must_use]
  pub fn back(&self) -> Vec3 {
    self.centre - Vec3::new(0.0, 0.0, self.radius)
  }
}

/// Where the eye on the figure's `side` sits, and how wide its opening is.
#[must_use]
pub fn eye_fit(measure: &HeadMeasure, side: f64) -> EyeFit {
  let at = measure.eye_at(side);
  let azimuth = at.x.atan2(at.z - measure.centre.z);
  let up = (at.y - measure.centre.y) / measure.half_height;
  let skin = surface_at(measure, azimuth, up);

  EyeFit {
    centre: Vec3::new(at.x, at.y, skin.z + EYE_PROUD - EYE_RADIUS),
    radius: EYE_RADIUS,
    skin,
    opening_width: OPENING_HALF_WIDE * 2.0,
    opening_height: OPENING_ABOVE + OPENING_BELOW,
  }
}

/// The eyeball, the iris and the pupil of the eye on `side`: three shapes.
pub(super) fn eye_ball(detail: &Detail, fit: &EyeFit) -> [Shape; 3] {
  let radii = Vec3::new(fit.radius, fit.radius, fit.radius);
  let iris_at = fit.centre + Vec3::new(0.0, 0.0, fit.radius - IRIS_PROUD);
  let pupil_at = fit.centre + Vec3::new(0.0, 0.0, fit.radius + IRIS_PROUD * 0.5);

  [
    egg(detail, fit.centre, radii, NEAR_CUTS - 1),
    egg(
      detail,
      iris_at,
      Vec3::new(IRIS_RADIUS, IRIS_RADIUS, IRIS_PROUD * 2.0),
      NEAR_CUTS - 2,
    ),
    egg(
      detail,
      pupil_at,
      Vec3::new(PUPIL_RADIUS, PUPIL_RADIUS, IRIS_PROUD),
      NEAR_CUTS - 2,
    ),
  ]
}

/// The paint of the white of an eye, the paint of the iris, and the paint of the pupil.
pub(super) fn eye_paints() -> [crate::mesh::Paint; 3] {
  [
    crate::mesh::Paint::new(EYE_WHITE, crate::mesh::Surface::Plain),
    crate::mesh::Paint::linear(IRIS_WHITE, crate::mesh::Surface::Glass),
    crate::mesh::Paint::new(PUPIL, crate::mesh::Surface::Plain),
  ]
}

/// The lids of the eye at `fit`: the lash line along the upper lid's edge, the upper lid,
/// the crease above it, and the lower lid. `detail` sets how finely they are cut.
pub(super) fn eye_lids(detail: &Detail, fit: &EyeFit) -> [Shape; 4] {
  let columns = detail.sides(LID_COLUMNS).max(4);
  let rows = detail.bands(LID_ROWS).max(1);

  [
    lid(fit, true, 0.0, LASH_SHARE, columns, rows.max(1)),
    lid(fit, true, LASH_SHARE, CREASE_FROM, columns, rows),
    lid(fit, true, CREASE_FROM, 1.0, columns, rows),
    lid(fit, false, 0.0, 1.0, columns, rows),
  ]
}

/// How much of the upper lid's edge the lash line takes, as a share of the lid's span.
const LASH_SHARE: f64 = 0.12;

/// Where above the upper lid's edge the crease begins, as a share of the lid's span.
const CREASE_FROM: f64 = 0.38;

/// One lid, as a sheet wrapping the ball: from the opening's edge (`from` of the way out)
/// to its far edge (`to`), across the eye from corner to corner.
fn lid(fit: &EyeFit, upper: bool, from: f64, to: f64, columns: usize, rows: usize) -> Shape {
  let radius = fit.radius + LID_LIFT;
  let columns = columns.max(2);
  let rows = rows.max(1);
  let mut shape = Shape::new();
  let mut grid: Vec<Vec<u32>> = Vec::with_capacity(rows + 1);

  for row in 0..=rows {
    let out = from + (to - from) * real(row) / real(rows);
    let line: Vec<u32> = (0..=columns)
      .map(|column| {
        let across = real(column) / real(columns) * 2.0 - 1.0;

        shape.point(lid_point(fit, radius, upper, across, out))
      })
      .collect();

    grid.push(line);
  }

  for row in 0..rows {
    for column in 0..columns {
      shape.quad(
        grid[row][column],
        grid[row][column + 1],
        grid[row + 1][column + 1],
        grid[row + 1][column],
      );
    }
  }

  face_outward(&mut shape, fit.centre);

  shape
}

/// The point of a lid at `across` of the way from corner to corner (-1 to 1) and `out` of
/// the way from the opening's edge to its far edge: on a ball a little larger than the
/// eyeball, so the lid follows its curve.
fn lid_point(fit: &EyeFit, radius: f64, upper: bool, across: f64, out: f64) -> Vec3 {
  let across = across.clamp(-1.0, 1.0);
  let flat = (1.0 - across * across).max(0.0).sqrt();
  let edge = if upper {
    OPENING_ABOVE * flat
  } else {
    -OPENING_BELOW * flat
  };
  let across_at = OPENING_HALF_WIDE * across;
  // How far round the eye the corner is, and how far up the opening's edge is.
  let round = (across_at / radius).clamp(-1.0, 1.0).asin();
  let height =
    (edge / radius).clamp(-1.0, 1.0).asin() + if upper { 1.0 } else { -1.0 } * out * LID_SPAN;
  let height = if upper {
    height.min(LID_LIMIT)
  } else {
    height.max(-LID_LIMIT)
  };

  fit.centre
    + Vec3::new(
      radius * round.sin() * height.cos(),
      radius * height.sin(),
      radius * round.cos() * height.cos(),
    )
}

/// Turns `shape` so that its triangles face away from `centre`: a lid built row by row
/// may come out wound either way, and it must be lit as the outside of the eye.
fn face_outward(shape: &mut Shape, centre: Vec3) {
  let Some([a, b, c]) = shape.corners().next() else {
    return;
  };
  let facing = (b - a).cross(c - a);
  let middle = (a + b + c) * (1.0 / 3.0);

  if facing.dot(middle - centre) < 0.0 {
    *shape = shape.clone().inside_out();
  }
}
