//! A stem as a closed tube whose skin can stand in and out of round from point to point:
//! what a trunk's ridges, its flaring foot and a palm's leaf scars are made of.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading};
use crate::number::{index, real};
use crate::shape::Shape;

/// The fewest sides a stem may have and still enclose a volume.
const FEWEST_SIDES: usize = 3;

/// A radius under this, in metres, brings a station of a stem to a single point: a
/// thousandth of a millimetre, the tip of a twig.
const TO_A_POINT: f64 = 1e-6;

/// One point of a stem's skin, as the rule that shapes the skin is told of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::prop::tree) struct Spot {
  /// Which side of the stem the point is on, counted round from the reference direction.
  pub(in crate::prop::tree) side: usize,
  /// How far round the stem the point is, in radians from the reference direction.
  pub(in crate::prop::tree) angle: f64,
  /// The middle of the stem at this station.
  pub(in crate::prop::tree) at: Vec3,
  /// The stem's radius at this station, in metres.
  pub(in crate::prop::tree) radius: f64,
  /// Which station of the path this is, from its foot.
  pub(in crate::prop::tree) station: usize,
}

/// A closed tube along `path`, a line of (point, radius) in metres, with `sides` flat
/// sides. `relief` says how far each point of the skin stands from the stem's middle as
/// a multiple of the radius there: 1 everywhere gives a round tube. Angles are counted
/// from `reference` (squared to the stem), so two stems that share a reference line up.
/// An end whose radius is zero comes to a point; any other end is closed by a flat cap.
pub(in crate::prop::tree) fn bark_tube(
  path: &[(Vec3, f64)],
  sides: usize,
  reference: Vec3,
  relief: impl Fn(&Spot) -> f64,
) -> Shape {
  let mut shape = Shape::new();
  let sides = sides.max(FEWEST_SIDES);
  let count = path.len();

  if count < 2 {
    return shape;
  }

  let around = index(sides);
  let mut held = reference;
  let mut rings: Vec<(u32, bool)> = Vec::with_capacity(count);

  for (station, &(at, radius)) in path.iter().enumerate() {
    let before = path[station.saturating_sub(1)].0;
    let after = path[(station + 1).min(count - 1)].0;
    let forward = (after - before).unit_or(Vec3::Y);
    let start = index(shape.points.len());

    // Carry the reference along the stem: square it to the new direction and go on.
    held = (held - forward * held.dot(forward)).unit_or(forward.any_square());

    if radius <= TO_A_POINT {
      shape.point(at);
      rings.push((start, false));

      continue;
    }

    let aside = held.cross(forward);

    for side in 0..sides {
      let angle = TAU * real(side) / real(sides);
      let out = held * angle.cos() + aside * angle.sin();
      let stands = relief(&Spot {
        side,
        angle,
        at,
        radius,
        station,
      });

      shape.point(at + out * (radius * stands));
    }

    rings.push((start, true));
  }

  let corner = |ring: (u32, bool), step: u32| ring.0 + if ring.1 { step % around } else { 0 };

  for pair in rings.windows(2) {
    let (near, far) = (pair[0], pair[1]);

    for step in 0..around {
      shape.quad(
        corner(near, step),
        corner(far, step),
        corner(far, step + 1),
        corner(near, step + 1),
      );
    }
  }

  // A flat cap on each end that is not a point: a fan about the station's middle.
  for (ring, &(at, _), last) in [
    (rings[0], &path[0], false),
    (rings[count - 1], &path[count - 1], true),
  ] {
    if !ring.1 {
      continue;
    }

    let middle = shape.point(at);

    for step in 0..around {
      let (a, b) = (corner(ring, step), corner(ring, step + 1));

      if last {
        shape.triangle(middle, b, a);
      } else {
        shape.triangle(middle, a, b);
      }
    }
  }

  shape
}

/// Adds a stem to `mesh` in bark: [`bark_tube`] along `path`, painted with `paint`,
/// with the grain of every point running the way the stem runs there (the direction
/// from the station of the path nearest the point to the next), so that bark runs
/// along a leaning limb or a lying log and not round it.
pub(in crate::prop::tree) fn add_stem(
  mesh: &mut Mesh,
  path: &[(Vec3, f64)],
  sides: usize,
  reference: Vec3,
  relief: impl Fn(&Spot) -> f64,
  paint: &Paint,
) {
  let runs = |point: Vec3| {
    let nearest = (0..path.len())
      .min_by(|&a, &b| {
        (path[a].0 - point)
          .length()
          .total_cmp(&(path[b].0 - point).length())
      })
      .unwrap_or(0);
    let (from, to) = (
      nearest.saturating_sub(1),
      (nearest + 1).min(path.len().saturating_sub(1)),
    );

    match (path.get(from), path.get(to)) {
      (Some(from), Some(to)) => (to.0 - from.0).unit_or(Vec3::ZERO),
      _ => Vec3::ZERO,
    }
  };

  mesh.add_along(
    &bark_tube(path, sides, reference, relief),
    paint,
    Shading::Soft,
    runs,
  );
}

/// The path with stations added so that none is more than `step` metres from the next,
/// each new one on the straight line between its neighbours with a radius in proportion:
/// a stem cut finely enough for its skin to change along it.
pub(in crate::prop::tree) fn resampled(path: &[(Vec3, f64)], step: f64) -> Vec<(Vec3, f64)> {
  let mut fine = Vec::with_capacity(path.len());

  for pair in path.windows(2) {
    let ((from, from_radius), (to, to_radius)) = (pair[0], pair[1]);
    let pieces = crate::number::whole(((to - from).length() / step.max(f64::MIN_POSITIVE)).ceil())
      .clamp(1, MOST_PIECES);

    for piece in 0..pieces {
      let share = real(piece) / real(pieces);

      fine.push((
        from.lerp(to, share),
        from_radius + (to_radius - from_radius) * share,
      ));
    }
  }

  fine.extend(path.last().copied());
  fine
}

/// The most pieces one span of a path is cut into, whatever step is asked for: a span is
/// never asked for more, and a mistaken step cannot then make a mesh without end.
const MOST_PIECES: usize = 256;
