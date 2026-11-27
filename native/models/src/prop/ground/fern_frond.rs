//! One frond of a fern: a midrib with paired, lobed leaflets that taper to the tip.

use crate::number::real;
use crate::shape::Shape;

use super::arc::ArcPoint;
use super::blade::{sheet_area, strip};

/// The share of a frond's length that is bare stalk below the first leaflets: a male
/// fern's stipe is a sixth to a quarter of the frond.
pub(super) const STALK_SHARE: f64 = 0.18;

/// Length of the longest leaflet (pinna), as a share of the frond's length: 11 cm on a
/// frond of a metre; a male fern's are 8–15 cm.
const LEAFLET_SHARE: f64 = 0.11;

/// Width of a leaflet, as a share of the frond's length: 2.2 cm on a frond of a metre; a
/// male fern's are 1.5–2.5 cm, nearly touching their neighbours.
const LEAFLET_WIDTH_SHARE: f64 = 0.022;

/// A leaflet is never wider than this share of its own length, so the short ones at the
/// tip stay leaflets and not discs.
const WIDEST_FOR_LENGTH: f64 = 0.4;

/// Where along the leafy part of a frond the leaflets are longest, as a share: a male
/// fern's frond is a lance, broadest below the middle.
const LONGEST_AT: f64 = 0.4;

/// Length of the lowest leaflets, as a share of the longest: about half.
const LOWEST_LEAFLET: f64 = 0.5;

/// Length of the last leaflets before the tip, as a share of the longest.
const LAST_LEAFLET: f64 = 0.08;

/// How far toward the frond's tip a leaflet points, as the cosine of its angle with the
/// midrib: about 75° from it.
const FORWARD: f64 = 0.26;

/// How far a leaflet rises from the plane of the frond, as a share of its length: the
/// two rows stand in a shallow V.
const RISE: f64 = 0.18;

/// How far a leaflet's tip sags below its own line, as a share of its length.
const SAG: f64 = 0.12;

/// How many lobes (pinnules) are cut into each side of a leaflet up close.
pub(super) const LOBES: usize = 5;

/// The share of a lobe's length along the leaflet's rib that its outer edge keeps: the
/// rest is the notch between it and the next lobe.
const LOBE_EDGE: f64 = 0.6;

/// How long the leaflets are at `share` of the way along the leafy part of a frond, as a
/// share of the longest.
fn outline(share: f64) -> f64 {
  if share < LONGEST_AT {
    LOWEST_LEAFLET + (1.0 - LOWEST_LEAFLET) * share / LONGEST_AT
  } else {
    LAST_LEAFLET + (1.0 - LAST_LEAFLET) * (1.0 - share) / (1.0 - LONGEST_AT)
  }
}

/// How far along the leafy part of the frond a station is, 0 at the first leaflets to 1
/// at the tip; negative on the bare stalk.
fn leafy_share(station: &ArcPoint) -> f64 {
  (station.share - STALK_SHARE) / (1.0 - STALK_SHARE)
}

/// One leaflet on one `side` (1 or -1) of the midrib at `station`: a rib with `lobes`
/// blunt lobes down each side, narrowing to its tip. With no lobes it is a plain
/// triangle `width` wide.
fn leaflet(
  shape: &mut Shape,
  station: &ArcPoint,
  side: f64,
  length: f64,
  width: f64,
  lobes: usize,
) {
  let out =
    (station.across * side + station.along * FORWARD + station.over * RISE).unit_or(station.across);
  let aside = out.cross(station.over).unit_or(station.along) * side;
  let rib = |share: f64| {
    station.at + out * (length * share) - station.over * (length * SAG * share * share)
  };
  let root = shape.point(rib(0.0));

  if lobes == 0 {
    let near = shape.point(rib(0.0) + aside * (width / 2.0));
    let far = shape.point(rib(0.0) - aside * (width / 2.0));
    let tip = shape.point(rib(1.0));

    shape.triangle(near, far, tip);

    return;
  }

  let mut before = root;

  for lobe in 0..lobes {
    let (from, to) = (real(lobe) / real(lobes), real(lobe + 1) / real(lobes));
    let span = to - from;
    let middle = from + span / 2.0;
    // The leaflet keeps its width for most of its length and closes over its last third.
    let half = width / 2.0 * (1.0 - middle * middle * middle);
    let after = shape.point(rib(to));

    for hand in [1.0, -1.0] {
      let a = shape.point(rib(middle - span * LOBE_EDGE / 2.0) + aside * (half * hand));
      let b = shape.point(rib(middle + span * LOBE_EDGE / 2.0) + aside * (half * hand));

      shape.quad(before, a, b, after);
    }

    before = after;
  }
}

/// The leaflets of a frond along `stations` (one pair at each station past the bare
/// stalk), `length` metres long in all. Every `every`th pair is built, `every` times
/// wider; with `lobes` of zero each is a plain triangle covering what the lobed one did.
pub(super) fn leaflets(stations: &[ArcPoint], length: f64, lobes: usize, every: usize) -> Shape {
  let mut shape = Shape::new();
  let pairs = stations
    .iter()
    .filter(|station| leafy_share(station) >= 0.0 && station.share < 1.0);

  for station in pairs.step_by(every.max(1)) {
    let long = length * LEAFLET_SHARE * outline(leafy_share(station));
    let wide = (length * LEAFLET_WIDTH_SHARE).min(long * WIDEST_FOR_LENGTH);

    for side in [1.0, -1.0] {
      let mut lobed = Shape::new();

      leaflet(&mut lobed, station, side, long, wide, LOBES);

      if lobes > 0 && every <= 1 {
        leaflet(&mut shape, station, side, long, wide, lobes);
      } else {
        // A triangle of the lobed leaflet's area, for itself and the ones left out.
        let base = 2.0 * sheet_area(&lobed) / long.max(f64::MIN_POSITIVE) * real(every.max(1));

        leaflet(&mut shape, station, side, long, base, 0);
      }
    }
  }

  shape
}

/// A whole frond as one creased sheet through `coarse` stations, covering what the
/// leaflets along `fine` stations cover: the lance outline their tips draw, narrowed by
/// the gaps between them. `widen` makes it stand for that many fronds.
pub(super) fn frond_card(fine: &[ArcPoint], coarse: &[ArcPoint], length: f64, widen: f64) -> Shape {
  let reach = |share: f64| {
    let leafy = (share - STALK_SHARE) / (1.0 - STALK_SHARE);

    if leafy < 0.0 {
      0.0
    } else {
      2.0 * length * LEAFLET_SHARE * outline(leafy)
    }
  };
  let full = strip(coarse, 0.0, false, reach);
  let cover =
    sheet_area(&leaflets(fine, length, LOBES, 1)) / sheet_area(&full).max(f64::MIN_POSITIVE);

  strip(coarse, length * LEAFLET_SHARE * RISE, false, |share| {
    reach(share) * cover * widen
  })
}
