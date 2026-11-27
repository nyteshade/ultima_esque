//! The outline of a turning, drawn smoothly through a few marks.

use crate::number::real;

/// The weights of a Catmull-Rom curve: the curve through four marks leaves the second
/// along half the line from the first to the third.
const TENSION: f64 = 0.5;

/// The outline through `marks`, each (radius, height) in metres, as a smooth curve with
/// `steps` points to each span between two marks: the swell and neck of a baluster or
/// a jug, which a turner cuts by eye through a few callipered diameters. It passes
/// through every mark; a radius never falls below zero. One step returns the marks.
pub(in crate::furniture) fn smoothed(marks: &[(f64, f64)], steps: usize) -> Vec<(f64, f64)> {
  let steps = steps.max(1);
  let Some(&last) = marks.last() else {
    return Vec::new();
  };
  let mark = |at: usize, back: usize, on: usize| {
    marks
      .get((at + on).saturating_sub(back).min(marks.len() - 1))
      .copied()
      .unwrap_or(last)
  };
  let mut outline = Vec::with_capacity(marks.len() * steps);

  for span in 0..marks.len() - 1 {
    let (before, from, to, after) = (
      mark(span, 1, 0),
      mark(span, 0, 0),
      mark(span, 0, 1),
      mark(span, 0, 2),
    );

    for step in 0..steps {
      let t = real(step) / real(steps);
      let curve = |p0: f64, p1: f64, p2: f64, p3: f64| {
        let (m1, m2) = ((p2 - p0) * TENSION, (p3 - p1) * TENSION);
        let (t2, t3) = (t * t, t * t * t);

        (2.0 * t3 - 3.0 * t2 + 1.0) * p1
          + (t3 - 2.0 * t2 + t) * m1
          + (-2.0 * t3 + 3.0 * t2) * p2
          + (t3 - t2) * m2
      };

      outline.push((
        curve(before.0, from.0, to.0, after.0).max(0.0),
        curve(before.1, from.1, to.1, after.1),
      ));
    }
  }

  outline.push(last);
  outline
}
