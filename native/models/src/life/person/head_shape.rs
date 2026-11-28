//! The skull and the face as one surface: a grid of rings and segments, pushed into
//! shape by named landmarks, and cut into the few colour regions the face has.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

use super::super::sculpt::outward;
use super::head_landmarks::{Landmark, landmarks, share};
use super::head_measure::HeadMeasure;

/// Rings from chin to crown up close: enough that the brow, the lips and the chin each
/// fall on a ring of their own.
const NEAR_RINGS: usize = 30;

/// Segments round the head up close: enough that the nose and the eyes are not cut by a
/// segment's edge.
const NEAR_SEGMENTS: usize = 56;

/// How flat the front of the face is: the power the cosine of the angle round from the
/// face is raised to on its way into the depth. One is a ball; under it the face is
/// flatter than a ball and the cheeks come forward.
const FACE_FLATNESS: f64 = 0.62;

/// How round the back of the skull is, as the same power: over one it is fuller than a
/// ball.
const SKULL_ROUNDNESS: f64 = 0.85;

/// Which colour region a triangle of the face belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Region {
  /// The skin of the face and skull.
  Skin,
  /// The lips, a little redder than the skin.
  Lips,
  /// The cheeks and the tip of the nose, a touch warmer than the rest.
  Warm,
}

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

/// Which region a point of the face belongs to, from where it lies.
fn region_of(measure: &HeadMeasure, point: Vec3) -> Region {
  let up = (point.y - measure.centre.y) / measure.half_height;
  let across = point.x / measure.half_width;
  let mouth = (measure.mouth_line - measure.centre.y) / measure.half_height;
  let nose = (measure.nose_base - measure.centre.y) / measure.half_height;
  let eye = (measure.eye_line - measure.centre.y) / measure.half_height;
  let half_mouth = measure.mouth_width / 2.0 / measure.half_width;
  let on_face = point.z > measure.centre.z;

  if on_face
    && (up - mouth).abs() < 0.075
    && across.abs() < half_mouth
    && point.z > measure.centre.z + measure.half_depth * 0.5
  {
    return Region::Lips;
  }

  if on_face && (up - nose).abs() < 0.06 && across.abs() < 0.16 {
    return Region::Warm;
  }

  if on_face && (up - (eye - 0.2)).abs() < 0.16 && (0.35..0.85).contains(&across.abs()) {
    return Region::Warm;
  }

  Region::Skin
}

/// The skull and the face, as one closed surface cut into its colour regions: each
/// region is a shape of its own, and the three share their edges exactly.
#[must_use]
pub(super) fn skull(measure: &HeadMeasure, detail: &Detail) -> [Shape; 3] {
  let marks = landmarks(measure);
  let rings = detail.bands(NEAR_RINGS).max(2);
  let segments = detail.sides(NEAR_SEGMENTS);
  let mut shapes = [Shape::new(), Shape::new(), Shape::new()];
  // The corner each region gives each point of the grid, ring by ring.
  let mut placed: [Vec<Vec<u32>>; 3] = [
    vec![Vec::new(); rings + 1],
    vec![Vec::new(); rings + 1],
    vec![Vec::new(); rings + 1],
  ];
  let mut grid: Vec<Vec<Vec3>> = Vec::with_capacity(rings + 1);

  for ring in 0..=rings {
    let up = real(ring) / real(rings) * 2.0 - 1.0;
    let count = if ring == 0 || ring == rings {
      1
    } else {
      segments
    };
    let row: Vec<Vec3> = (0..count)
      .map(|segment| surface(measure, TAU * real(segment) / real(segments), up, &marks))
      .collect();

    for (shape, rows) in shapes.iter_mut().zip(placed.iter_mut()) {
      rows[ring] = row.iter().map(|point| shape.point(*point)).collect();
    }

    grid.push(row);
  }

  for ring in 0..rings {
    let (near, far) = (&grid[ring], &grid[ring + 1]);

    for segment in 0..segments {
      let next = (segment + 1) % segments;
      let corners: [Vec3; 4] = if near.len() == 1 {
        [near[0], far[next], far[segment], far[segment]]
      } else if far.len() == 1 {
        [near[segment], near[next], far[0], far[0]]
      } else {
        [near[segment], near[next], far[next], far[segment]]
      };
      let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * QUARTER;
      let which = match region_of(measure, middle) {
        Region::Skin => 0,
        Region::Lips => 1,
        Region::Warm => 2,
      };
      let rows = &placed[which];
      let shape = &mut shapes[which];

      if near.len() == 1 {
        shape.triangle(rows[ring][0], rows[ring + 1][next], rows[ring + 1][segment]);
      } else if far.len() == 1 {
        shape.triangle(rows[ring][segment], rows[ring][next], rows[ring + 1][0]);
      } else {
        shape.quad(
          rows[ring][segment],
          rows[ring][next],
          rows[ring + 1][next],
          rows[ring + 1][segment],
        );
      }
    }
  }

  shapes.map(outward)
}

/// A quarter, for the middle of four corners.
const QUARTER: f64 = 0.25;

/// A half, for the share of a landmark that is held at each place round the head.
const HALF: f64 = 0.5;
