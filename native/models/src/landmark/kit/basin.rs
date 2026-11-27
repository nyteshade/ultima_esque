//! Stone basins: a trough or a cistern hollowed from the block, with rounded corners.

use std::f64::consts::FRAC_PI_2;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{real, whole};
use crate::shape::{Station, block, scatter, sweep};

use super::kit::Kit;

/// How many pieces a basin's rounded corner is cut into up close.
const CORNER_PIECES: usize = 5;

/// The least radius the middle of the wall turns a corner at, as a share of the wall's
/// thickness: over a half, so the inside of the corner keeps a radius of its own.
const LEAST_TURN: f64 = 0.75;

/// A stone basin, in metres: a wall round a rectangle with rounded corners, on a floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Basin {
  /// Outside size: along x, up, and along z.
  pub(crate) size: [f64; 3],
  /// Thickness of its wall.
  pub(crate) wall: f64,
  /// Thickness of its floor.
  pub(crate) floor: f64,
  /// Radius of its outside corners.
  pub(crate) corner: f64,
  /// How its faces are dressed: the size of a pick mark and its depth.
  pub(crate) rough: (f64, f64),
}

impl Kit {
  /// Adds a stone basin with the middle of its underside at `base`: hollow up close,
  /// a solid block of the same size from far off.
  pub(crate) fn basin(&mut self, basin: &Basin, base: Vec3, paint: &Paint, seed: u32) {
    let [long, tall, wide] = basin.size;

    if !self.is_close() {
      self.boxed(basin.size, base, paint);

      return;
    }

    let grain = self.grain(basin.rough.0);
    let (half_x, half_z) = (long / 2.0 - basin.wall / 2.0, wide / 2.0 - basin.wall / 2.0);
    let turn = (basin.corner - basin.wall / 2.0)
      .max(basin.wall * LEAST_TURN)
      .min(half_x.min(half_z));
    let pieces = self.bands(CORNER_PIECES);
    let mut path: Vec<Vec3> = Vec::new();

    // Round the four corners in turn, with the straight sides cut to the grain between.
    for quarter in 0..4_usize {
      let (sx, sz) = match quarter {
        0 => (1.0, 1.0),
        1 => (-1.0, 1.0),
        2 => (-1.0, -1.0),
        _ => (1.0, -1.0),
      };
      let middle = Vec3::new(sx * (half_x - turn), 0.0, sz * (half_z - turn));
      let start = real(quarter) * FRAC_PI_2;
      let arc: Vec<Vec3> = (0..=pieces)
        .map(|piece| {
          let angle = start + FRAC_PI_2 * real(piece) / real(pieces);

          middle + Vec3::new(angle.cos(), 0.0, angle.sin()) * turn
        })
        .collect();

      if let (Some(&last), Some(&next)) = (path.last(), arc.first()) {
        let cuts = whole((next - last).length() / grain);

        for cut in 1..=cuts {
          path.push(last.lerp(next, real(cut) / real(cuts + 1)));
        }
      }

      path.extend(arc);
    }

    if let (Some(&last), Some(&first)) = (path.last(), path.first()) {
      let cuts = whole((first - last).length() / grain);

      for cut in 1..=cuts {
        path.push(last.lerp(first, real(cut) / real(cuts + 1)));
      }
    }

    let stations: Vec<Station> = path
      .into_iter()
      .map(|at| Station {
        at: at + Vec3::Y * (tall / 2.0),
        scale: 1.0,
      })
      .collect();
    let (w, t) = (basin.wall / 2.0, tall / 2.0);
    let rise = whole(tall / grain).max(1);
    let mut section: Vec<(f64, f64)> = Vec::new();

    for step in 0..=rise {
      section.push((w, -t + tall * real(step) / real(rise)));
    }

    for step in 0..=rise {
      section.push((-w, t - tall * real(step) / real(rise)));
    }

    let depth = basin.rough.1;
    let ring = sweep(&section, &stations, Vec3::Y, true)
      .bent(|point| {
        point + Vec3::new(point.x, 0.0, point.z).unit_or(Vec3::X) * (depth * scatter(point, seed))
      })
      .moved(base);

    self.add(&ring, paint, Shading::Soft);
    self.add(
      &block(long - basin.wall, basin.floor, wide - basin.wall).moved(base),
      paint,
      Shading::Flat,
    );
  }
}
