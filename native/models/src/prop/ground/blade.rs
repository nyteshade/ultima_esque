//! A blade: a narrow leaf that tapers to a point along a curve.

use crate::shape::Shape;

use super::arc::Arc;

/// The power of the taper: a blade's width falls off as one less this power of the way
/// along. Two keeps a blade near its full width for its lower half and brings it to a
/// point over the upper, as a grass blade does.
const TAPER_POWER: i32 = 2;

/// A blade as an open sheet: `width` metres wide at the root, tapering to a point at the
/// tip of `arc`, cut into `steps` along its length. With a `fold` (metres the midrib sits
/// below the edges at the root) it is creased down the middle into a shallow V, which is
/// what lets a real blade stand up; zero gives a flat strip of half the triangles.
pub(super) fn blade(arc: &Arc, width: f64, fold: f64, steps: usize) -> Shape {
  strip(arc, fold, steps, false, |share: f64| {
    width * (1.0 - share.powi(TAPER_POWER))
  })
}

/// A lance-shaped sheet along `arc`: narrow where it starts, `width` metres wide a third
/// of the way along and drawn out to a point. A reed's plume, an ear of wheat, a strap
/// of kelp. Flat, cut into `steps` along its length. `on_edge` turns the sheet a quarter
/// turn about its own line, so two of them cross.
pub(super) fn lance(arc: &Arc, width: f64, steps: usize, on_edge: bool) -> Shape {
  strip(arc, 0.0, steps, on_edge, |share| {
    let swell = (share / LANCE_WIDEST).min(1.0);
    let draw = 1.0
      - ((share - LANCE_WIDEST) / (1.0 - LANCE_WIDEST))
        .max(0.0)
        .powi(TAPER_POWER);

    width * (LANCE_ROOT + (1.0 - LANCE_ROOT) * swell) * draw
  })
}

/// Where along a lance it is widest, as a share of its length.
const LANCE_WIDEST: f64 = 0.35;

/// The width of a lance where it starts, as a share of its widest.
const LANCE_ROOT: f64 = 0.25;

/// A sheet along `arc` whose width at each share of the way along is `width_at`, ending
/// in a point; creased by `fold` metres at the root if that is more than zero. `on_edge`
/// lays its width in the plane of the curve instead of across it.
fn strip(
  arc: &Arc,
  fold: f64,
  steps: usize,
  on_edge: bool,
  width_at: impl Fn(f64) -> f64,
) -> Shape {
  let mut shape = Shape::new();
  let points = arc.points(steps);
  let folded = fold > 0.0;
  let Some((tip, body)) = points.split_last() else {
    return shape;
  };
  // Each station below the tip is a row of two points, or three with a midrib.
  let rows: Vec<Vec<u32>> = body
    .iter()
    .map(|station| {
      let wide = if on_edge {
        station.over
      } else {
        station.across
      };
      let half = wide * (width_at(station.share) / 2.0);
      let mut row = vec![shape.point(station.at - half)];

      if folded {
        let taper = 1.0 - station.share.powi(TAPER_POWER);

        row.push(shape.point(station.at - station.over * (fold * taper)));
      }

      row.push(shape.point(station.at + half));
      row
    })
    .collect();
  let end = shape.point(tip.at);

  for pair in rows.windows(2) {
    if let [near, far] = pair {
      for (a, b) in near.windows(2).zip(far.windows(2)) {
        if let ([a0, a1], [b0, b1]) = (a, b) {
          shape.quad(*a0, *a1, *b1, *b0);
        }
      }
    }
  }

  if let Some(last) = rows.last() {
    for edge in last.windows(2) {
      if let [a, b] = edge {
        shape.triangle(*a, *b, end);
      }
    }
  }

  shape
}
