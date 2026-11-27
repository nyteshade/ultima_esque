//! A blade: a narrow leaf that tapers to a point along a curve.

use crate::math::Vec3;
use crate::number::real;
use crate::shape::{Shape, ribbon};

use super::arc::ArcPoint;

/// A blade as an open sheet along `stations`: `width` metres wide at the first and
/// tapering evenly to a point at the last, as a grass leaf does. With a `fold` (metres
/// the midrib sits below the edges at the root) it is creased down the middle into a
/// shallow V, which is what lets a real blade stand up; zero gives a flat strip of half
/// the triangles. An even taper is the same shape however few stations it is given, so
/// a blade keeps its outline from one level of detail to the next.
pub(super) fn blade(stations: &[ArcPoint], width: f64, fold: f64) -> Shape {
  strip(stations, fold, false, |share: f64| width * (1.0 - share))
}

/// A lance-shaped sheet along `stations`: narrow where it starts, `width` metres wide a
/// third of the way along and drawn out evenly to a point. A reed's plume, an ear of
/// wheat, a strap of kelp. Flat. `on_edge` turns the sheet a quarter turn about its own
/// line, so two of them cross.
pub(super) fn lance(stations: &[ArcPoint], width: f64, on_edge: bool) -> Shape {
  strip(stations, 0.0, on_edge, |share| {
    let swell = (share / LANCE_WIDEST).min(1.0);
    let draw = 1.0 - ((share - LANCE_WIDEST) / (1.0 - LANCE_WIDEST)).max(0.0);

    width * (LANCE_ROOT + (1.0 - LANCE_ROOT) * swell) * draw
  })
}

/// Where along a lance it is widest, as a share of its length.
const LANCE_WIDEST: f64 = 1.0 / 3.0;

/// The width of a lance where it starts, as a share of its widest.
const LANCE_ROOT: f64 = 0.25;

/// A sheet along `points` whose width at each share of the way along is `width_at`,
/// ending in a point; creased by `fold` metres at the root if that is more than zero.
/// `on_edge` lays its width in the plane of the curve instead of across it.
pub(super) fn strip(
  points: &[ArcPoint],
  fold: f64,
  on_edge: bool,
  width_at: impl Fn(f64) -> f64,
) -> Shape {
  let mut shape = Shape::new();
  let folded = fold > 0.0;
  // Cut into few steps, a strip's straight sides may run inside its true outline;
  // widen it by what that loses, so it covers the same at every level of detail.
  let shares: Vec<f64> = points.iter().map(|point| point.share).collect();
  let gain = true_area(&width_at) / cut_area(&width_at, &shares).max(f64::MIN_POSITIVE);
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
      let half = wide * (width_at(station.share) * gain / 2.0);
      let mut row = vec![shape.point(station.at - half)];

      if folded {
        let taper = 1.0 - station.share;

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

/// How many steps a strip's outline is measured over to find its true area: enough that
/// the straight pieces between them lose under a thousandth of it.
const AREA_SAMPLES: usize = 64;

/// The area of a strip of unit length whose width at each share of the way along is
/// `width_at`, measured over [`AREA_SAMPLES`] steps.
fn true_area(width_at: &impl Fn(f64) -> f64) -> f64 {
  let shares: Vec<f64> = (0..=AREA_SAMPLES)
    .map(|step| real(step) / real(AREA_SAMPLES))
    .collect();

  cut_area(width_at, &shares)
}

/// The area of a strip of unit length cut at `shares` of the way along, whose width at
/// each is `width_at` and which ends in a point: the sum of the trapezoids between.
fn cut_area(width_at: &impl Fn(f64) -> f64, shares: &[f64]) -> f64 {
  shares
    .windows(2)
    .map(|pair| match pair {
      [near, far] => {
        let end = if *far >= 1.0 { 0.0 } else { width_at(*far) };

        (width_at(*near) + end) / 2.0 * (far - near)
      }
      _ => 0.0,
    })
    .sum()
}

/// Two ribbons crossed along a line of stations, each `width` metres wide: a round stem
/// drawn as the fewest faces that are never edge-on, whichever side it is seen from.
pub(super) fn crossed(stations: &[ArcPoint], width: f64) -> Shape {
  let half = width / 2.0;
  let flat: Vec<(Vec3, Vec3)> = stations
    .iter()
    .map(|station| (station.at, station.across * half))
    .collect();
  let upright: Vec<(Vec3, Vec3)> = stations
    .iter()
    .map(|station| (station.at, station.over * half))
    .collect();
  let mut shape = ribbon(&flat);

  shape.merge(&ribbon(&upright));
  shape
}

/// The area of an open sheet, in square metres: what a stand-in for it must cover.
pub(super) fn sheet_area(shape: &Shape) -> f64 {
  shape
    .corners()
    .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
    .sum()
}
