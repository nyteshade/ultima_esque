//! The skull and the face as one surface: a grid of rings and segments, pushed into
//! shape by named landmarks, cut fine where the face is.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::super::sculpt::outward;
use super::face_grid::{azimuth, fine, rings as rings_of, segments as segments_of, up};
use super::head_landmarks::{Landmark, landmarks, share};
use super::head_measure::HeadMeasure;

/// Rings from chin to crown at a level built by halving: enough that the brow, the lips
/// and the chin each fall on a ring of their own.
const COARSE_RINGS: usize = 30;

/// Segments round the head at a level built by halving: enough that the nose and the eyes
/// are not cut by a segment's edge.
const COARSE_SEGMENTS: usize = 56;

/// How flat the front of the face is: the power the cosine of the angle round from the
/// face is raised to on its way into the depth. One is a ball; under it the face is
/// flatter than a ball and the cheeks come forward.
const FACE_FLATNESS: f64 = 0.62;

/// How round the back of the skull is, as the same power: over one it is fuller than a
/// ball.
const SKULL_ROUNDNESS: f64 = 0.85;

/// The point on the head's surface at `azimuth` radians round from the face and `up` as a
/// share of the half height, pushed by the landmarks: the skull, the face and the jaw as
/// one skin.
fn surface(measure: &HeadMeasure, azimuth: f64, up: f64, marks: &[Landmark]) -> Vec3 {
  let reach = (1.0 - up * up).max(0.0).sqrt();
  let (sin, cos) = azimuth.sin_cos();
  // The face is flatter than a ball and the back of the skull rounder.
  let depth = if cos >= 0.0 {
    cos.powf(FACE_FLATNESS)
  } else {
    -(-cos).powf(SKULL_ROUNDNESS)
  };
  let across = reach * sin;
  let base = Vec3::new(
    measure.half_width * across,
    measure.centre.y + measure.half_height * up,
    measure.centre.z + measure.half_depth * reach * depth,
  );

  // A push that stands a feature out of the face is held to the face: without this the
  // nose and the lips would also foul the back of the skull, and cut a groove in it at
  // their own height. A landmark is held by how far round the head it is from the face,
  // in full there and gone at the back. The one push that goes the other way, which
  // makes the back of the skull fuller, is not held anywhere.
  let facing = ((HALF + HALF * cos).clamp(0.0, 1.0)).powi(2);

  marks.iter().fold(base, |point, landmark| {
    let hold = if landmark.push.z < 0.0 { 1.0 } else { facing };

    point + landmark.push * (share(landmark, across, up) * hold)
  })
}

/// The point on the head's surface at `azimuth` radians round from the face and `up` as a
/// share of the half height: where the hair starts and where it lies.
#[must_use]
pub(super) fn surface_at(measure: &HeadMeasure, azimuth: f64, up: f64) -> Vec3 {
  surface(measure, azimuth, up, &landmarks(measure))
}

/// How far outside the skull `point` is, in metres, measured along the line from the
/// middle of the head through it: positive outside the skin, negative inside it, and
/// nothing on it. A test uses it to say whether a corner of hair stands off the head.
#[must_use]
pub fn skull_distance(measure: &HeadMeasure, point: Vec3) -> f64 {
  let marks = landmarks(measure);
  let offset = point - measure.centre;
  let aim = offset.unit_or(Vec3::Y);
  let direction = |azimuth: f64, up: f64| {
    (surface(measure, azimuth, up, &marks) - measure.centre).unit_or(Vec3::Y)
  };
  // How far apart the skin's direction is from the point's, from nought for the same
  // direction to four for the opposite one.
  let apart = |azimuth: f64, up: f64| {
    let away = direction(azimuth, up) - aim;

    away.dot(away)
  };
  let up = (offset.y / measure.half_height).clamp(-1.0, 1.0);
  let mut best = (0.0, up);
  let mut nearest = f64::MAX;

  // Round the head at the point's own height first, then narrow both ways at once: the
  // skin is pushed in and out by the landmarks, so no formula gives the direction.
  for round in 0..COARSE_ROUND {
    let azimuth = TAU * real(round) / real(COARSE_ROUND);
    let error = apart(azimuth, up);

    if error < nearest {
      nearest = error;
      best = (azimuth, up);
    }
  }

  let mut step = (TAU / real(COARSE_ROUND), CLOSE_IN_HEIGHT);

  for _ in 0..CLOSE_IN {
    step = (step.0 / 2.0, step.1 / 2.0);
    let (around, height) = best;

    for side in -1..=1 {
      for above in -1..=1 {
        let azimuth = around + step.0 * signed(side);
        let other = (height + step.1 * signed(above)).clamp(-1.0, 1.0);
        let error = apart(azimuth, other);

        if error < nearest {
          nearest = error;
          best = (azimuth, other);
        }
      }
    }
  }

  let skin = surface(measure, best.0, best.1, &marks);

  offset.length() - (skin - measure.centre).length()
}

/// How many points round the head the skin's direction is first looked for at.
const COARSE_ROUND: usize = 16;

/// How far up the head the search for the skin's direction first steps, as a share of the
/// half height.
const CLOSE_IN_HEIGHT: f64 = 0.2;

/// How many times the search for the skin's direction halves its step: sixteen leaves it
/// within a tenth of a millimetre at the head's own size.
const CLOSE_IN: u32 = 16;

/// A step of a search as a number: `-1`, `0` or `1` from a loop over that range.
fn signed(step: i32) -> f64 {
  f64::from(step)
}

/// The skull and the face, as one closed surface. Up close the bands that cross the face
/// are finer than those round the back of the skull, so a lid crease and a nostril are
/// not lost between two rings.
#[must_use]
pub(super) fn skull(measure: &HeadMeasure, detail: &Detail) -> Shape {
  let marks = landmarks(measure);
  let fine = fine(detail);
  let rings = rings_of(detail, COARSE_RINGS);
  let segments = segments_of(detail, COARSE_SEGMENTS);
  let mut shape = Shape::new();
  let mut grid: Vec<Vec<u32>> = Vec::with_capacity(rings + 1);

  for ring in 0..=rings {
    let height = up(fine, rings, ring);
    let count = if ring == 0 || ring == rings {
      1
    } else {
      segments
    };
    let row: Vec<u32> = (0..count)
      .map(|segment| {
        let round = azimuth(fine, segments, segment);

        shape.point(surface(measure, round, height, &marks))
      })
      .collect();

    grid.push(row);
  }

  for ring in 0..rings {
    let (near, far) = (&grid[ring], &grid[ring + 1]);

    for segment in 0..segments {
      let next = (segment + 1) % segments;

      if near.len() == 1 {
        shape.triangle(near[0], far[next], far[segment]);
      } else if far.len() == 1 {
        shape.triangle(near[segment], near[next], far[0]);
      } else {
        shape.quad(near[segment], near[next], far[next], far[segment]);
      }
    }
  }

  outward(shape)
}

/// A half, for the share of a landmark that is held at each place round the head.
const HALF: f64 = 0.5;
