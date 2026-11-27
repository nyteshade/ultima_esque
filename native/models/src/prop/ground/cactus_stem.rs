//! One ribbed stem of a columnar cactus, and the spines along its ribs.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::Vec3;
use crate::number::{place, real};
use crate::shape::{Shape, Station, sweep};

/// How deep the grooves between ribs are, as a share of the radius: a saguaro's pleats
/// are a fifth of its radius when it is full of water, deeper in a drought.
const FLUTE: f64 = 0.2;

/// A stem as built: its skin, and where spines stand on it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stem {
  /// The closed skin.
  pub(super) skin: Shape,
  /// Each spine cluster: where on a rib's crest, and the way out of the stem there (one
  /// metre long).
  pub(super) areoles: Vec<(Vec3, Vec3)>,
}

/// The outline of a ribbed stem of radius one: `ribs` rounded pleats, each drawn with
/// `cut` points, the first of them on its crest. With one point to a rib the stem is
/// plainly round.
pub(super) fn ribbed(ribs: usize, cut: usize) -> Vec<(f64, f64)> {
  let around = ribs * cut.max(1);

  (0..around)
    .map(|at| {
      let angle = TAU * real(at) / real(around);
      // A cosine from crest to groove and back, once per rib.
      let groove = (1.0 - (angle * real(ribs)).cos()) / 2.0;
      let radius = if cut > 1 { 1.0 - FLUTE * groove } else { 1.0 };

      (radius * angle.cos(), radius * angle.sin())
    })
    .collect()
}

/// A stem along `path`, each point with the radius there, rounded off over its last
/// radius into a dome of `dome` steps; the path's last point is the very top. `outline`
/// is from [`ribbed`] with `cut` points to a rib; a spine cluster stands on each rib's
/// crest at every station of the path.
pub(super) fn stem(
  outline: &[(f64, f64)],
  cut: usize,
  path: &[(Vec3, f64)],
  dome: usize,
  hint: Vec3,
) -> Stem {
  let mut stations: Vec<Station> = path
    .iter()
    .map(|&(at, scale)| Station { at, scale })
    .collect();
  let (Some(top), Some(below)) = (stations.pop(), stations.last().copied()) else {
    return Stem {
      skin: Shape::new(),
      areoles: Vec::new(),
    };
  };
  let up = (top.at - below.at).unit_or(Vec3::Y);
  let base = top.at - up * top.scale;

  // The straight part stops a radius short of the top; the dome is a quarter circle.
  stations.push(Station {
    at: base,
    scale: top.scale,
  });

  for step in 1..dome {
    let angle = FRAC_PI_2 * real(step) / real(dome);

    stations.push(Station {
      at: base + up * (top.scale * angle.sin()),
      scale: top.scale * angle.cos(),
    });
  }

  stations.push(Station {
    at: top.at,
    scale: 0.0,
  });

  let skin = sweep(outline, &stations, hint, false);
  // Every station but the last is a ring of the outline's points, in the outline's
  // order: the crest of each rib is every `cut`th of them.
  let areoles = stations
    .iter()
    .take(stations.len() - 1)
    .enumerate()
    .skip(1)
    .flat_map(|(ring, station)| {
      let skin = &skin;

      (0..outline.len())
        .step_by(cut.max(1))
        .filter_map(move |at| {
          let point = *skin
            .points
            .get(place(u32::try_from(ring * outline.len() + at).ok()?))?;

          Some((point, (point - station.at).unit_or(Vec3::Y)))
        })
    })
    .collect();

  Stem { skin, areoles }
}

/// The spines of every cluster in `areoles` as one sheet: `count` thin spines to a
/// cluster, `length` metres long and `width` at the root, the first straight out of the
/// stem and the rest splayed round it.
pub(super) fn spines(areoles: &[(Vec3, Vec3)], count: usize, length: f64, width: f64) -> Shape {
  let mut shape = Shape::new();

  for &(at, out) in areoles {
    let aside = out.any_square();

    for spine in 0..count {
      let toward = if spine == 0 {
        out
      } else {
        let round = aside.turned_about(
          out,
          TAU * real(spine) / real(count.saturating_sub(1).max(1)),
        );

        (out * SPLAY.cos() + round * SPLAY.sin()).unit_or(out)
      };
      let flat = toward.any_square() * (width / 2.0);
      let reach = if spine == 0 {
        length
      } else {
        length * RADIAL_SHARE
      };
      let (a, b, tip) = (
        shape.point(at - flat),
        shape.point(at + flat),
        shape.point(at + toward * reach),
      );

      shape.triangle(a, b, tip);
    }
  }

  shape
}

/// How far the outer spines of a cluster lean from the middle one, in radians: about
/// 60°, lying half along the rib.
const SPLAY: f64 = 1.05;

/// Length of the outer spines of a cluster, as a share of the middle one's.
const RADIAL_SHARE: f64 = 0.6;
