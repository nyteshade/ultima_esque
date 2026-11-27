//! A box with its edges and corners worn round.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::faced_out::faced_out;

/// Points nearer than this, in metres, are one point: a hundredth of a millimetre. The
/// rings of the rounding all come to the same four points at the top and the bottom of
/// the box, and joining them there is what closes its flat faces.
const SAME_POINT: f64 = 1e-5;

/// The rounding is held to this share of half the smallest side: just under all of it,
/// so a face keeps some width and no triangle collapses.
const LARGEST_ROUNDING_SHARE: f64 = 0.95;

/// The four quarters of the way round a box.
const QUARTERS: usize = 4;

/// A closed box `size` (width, height, depth) metres, standing on y = 0 with its middle
/// over the origin, with every edge and corner rounded to `radius` metres in `steps`
/// flat strips: one step is a plain chamfer, more make the worn round of an old
/// timber, a cushion or a river stone. The radius is held under half the smallest side.
pub(in crate::furniture) fn rounded_block(size: [f64; 3], radius: f64, steps: usize) -> Shape {
  let steps = steps.max(1);
  let half = Vec3::new(size[0] / 2.0, size[1] / 2.0, size[2] / 2.0);
  let most = (half.x.min(half.y).min(half.z) * LARGEST_ROUNDING_SHARE).max(0.0);
  let radius = radius.clamp(0.0, most);
  let inner = Vec3::new(half.x - radius, half.y - radius, half.z - radius);
  let mut shape = Shape::new();
  let mut known: BTreeMap<[i64; 3], u32> = BTreeMap::new();
  let mut point = |shape: &mut Shape, at: Vec3| {
    let key = [at.x, at.y, at.z].map(|part| crate::number::whole_signed(part / SAME_POINT));

    *known.entry(key).or_insert_with(|| shape.point(at))
  };
  // The box is a ball cut into eight and drawn apart: each ring of the ball is walked
  // quarter by quarter, and each quarter is moved out to its own corner of the box.
  let rings: Vec<Vec<u32>> = [-1.0, 1.0]
    .into_iter()
    .flat_map(|upper: f64| (0..=steps).map(move |step| (upper, step)))
    .map(|(upper, step)| {
      // From the pole to the waist below it, and from the waist to the pole above.
      let tilt = FRAC_PI_2 * real(if upper < 0.0 { steps - step } else { step }) / real(steps);
      let (rise, reach) = (tilt.sin() * upper, tilt.cos());

      (0..QUARTERS)
        .flat_map(|quarter| (0..=steps).map(move |step| (quarter, step)))
        .map(|(quarter, step)| {
          let angle = FRAC_PI_2 * (real(quarter) + real(step) / real(steps));
          let (sin, cos) = angle.sin_cos();
          let corner = FRAC_PI_2 * (real(quarter) + 0.5);
          let at = Vec3::new(
            inner.x * corner.cos().signum() + radius * reach * cos,
            half.y + inner.y * upper + radius * rise,
            inner.z * corner.sin().signum() + radius * reach * sin,
          );

          point(&mut shape, at)
        })
        .collect()
    })
    .collect();

  for pair in rings.windows(2) {
    let around = pair[0].len();

    for at in 0..around {
      let next = (at + 1) % around;

      shape.quad(pair[0][at], pair[0][next], pair[1][next], pair[1][at]);
    }
  }

  // The flat top and bottom: the four points each pole's ring comes to.
  for (ring, upward) in [(rings.first(), false), (rings.last(), true)] {
    let Some(ring) = ring else {
      continue;
    };
    let corners: Vec<u32> = (0..QUARTERS)
      .filter_map(|quarter| ring.get(quarter * (steps + 1)).copied())
      .collect();

    if let [a, b, c, d] = corners[..] {
      if upward {
        shape.quad(a, b, c, d);
      } else {
        shape.quad(a, d, c, b);
      }
    }
  }

  faced_out(shape)
}
