//! Flat outlines: the cross-sections that get swept and the caps that close them.

use std::f64::consts::TAU;

use crate::number::real;

/// The outline of a circle of `radius` metres as `sides` points, counter-clockwise.
#[must_use]
pub fn circle_outline(radius: f64, sides: usize) -> Vec<(f64, f64)> {
  (0..sides)
    .map(|side| {
      let angle = TAU * real(side) / real(sides);

      (radius * angle.cos(), radius * angle.sin())
    })
    .collect()
}

/// Twice the area of the outline, positive when it runs counter-clockwise.
fn doubled_area(outline: &[(f64, f64)]) -> f64 {
  (0..outline.len())
    .map(|at| {
      let (a, b) = (outline[at], outline[(at + 1) % outline.len()]);

      a.0 * b.1 - b.0 * a.1
    })
    .sum()
}

/// The outline running counter-clockwise: as it is, or reversed.
pub(super) fn counter_clockwise(outline: &[(f64, f64)]) -> Vec<(f64, f64)> {
  let mut turned = outline.to_vec();

  if doubled_area(outline) < 0.0 {
    turned.reverse();
  }

  turned
}

/// Which side of the line from `a` to `b` the point `c` is on: positive to the left.
fn side(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
  (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Twice the least area an ear may have, in square metres: a corner flatter than this
/// is three points on a line, and clipping it would leave a triangle too thin to draw.
/// A hundredth of a square millimetre.
const LEAST_EAR: f64 = 2e-8;

/// Cuts a flat outline that does not cross itself into triangles, by clipping ears.
/// Returns positions in `outline`, three per triangle, each triangle counter-clockwise
/// whichever way the outline runs. An outline of fewer than three points gives nothing.
#[must_use]
pub fn triangulate(outline: &[(f64, f64)]) -> Vec<[usize; 3]> {
  let mut left: Vec<usize> = (0..outline.len()).collect();
  let mut triangles = Vec::with_capacity(outline.len().saturating_sub(2));

  if doubled_area(outline) < 0.0 {
    left.reverse();
  }

  while left.len() > 2 {
    let count = left.len();
    let ear = (0..count).find(|&at| {
      let (a, b, c) = (
        left[(at + count - 1) % count],
        left[at],
        left[(at + 1) % count],
      );
      let (pa, pb, pc) = (outline[a], outline[b], outline[c]);

      // A corner is an ear when it turns left and no other point lies inside it.
      side(pa, pb, pc) > LEAST_EAR
        && !left.iter().any(|&other| {
          let p = outline[other];

          other != a
            && other != b
            && other != c
            && side(pa, pb, p) >= 0.0
            && side(pb, pc, p) >= 0.0
            && side(pc, pa, p) >= 0.0
        })
    });
    // An outline with no ear left runs along a line or crosses itself; whatever is left
    // has no area worth a triangle.
    let Some(at) = ear else {
      break;
    };

    triangles.push([
      left[(at + count - 1) % count],
      left[at],
      left[(at + 1) % count],
    ]);
    left.remove(at);
  }

  triangles
}
