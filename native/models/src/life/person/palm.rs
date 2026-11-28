//! The palm of a hand: the padded block it hangs from, with the hollow a hand cups with,
//! the swell of its bones on the back and the heel at its base.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::Shape;

use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::egg;
use super::hand::{HandSize, put};
use super::parts::skin;

/// How far above the wrist crease the palm's top ring reaches, in metres, so that it laps
/// over the arm's wrist rather than butting against it.
const WRIST_LAP: f64 = 0.012;

/// The middle finger's share of the hand's length, wrist crease to fingertip: 44 %.
pub(super) const MIDDLE_FINGER_SHARE: f64 = 0.44;

/// How thick the palm is front to back, as a share of its width: a hand is narrower through
/// than across.
pub(super) const PALM_DEPTH_SHARE: f64 = 0.36;

/// How deep the hollow of the palm is, in metres: a hand cups a little even at rest.
const PALM_HOLLOW: f64 = 0.004;

/// How wide the palm is at the wrist crease, as a share of its width at the knuckles.
const WRIST_NARROWNESS: f64 = 0.7;

/// How much thicker the palm is at its heel than at the knuckles: the padded base of the
/// hand.
const HEEL_FULLNESS: f64 = 1.3;

/// How square a ring of the palm is: four makes it a rounded rectangle rather than an
/// oval.
pub(super) const PALM_SQUARENESS: f64 = 4.0;

/// How much darker the back of a hand is painted than its palm.
const BACK_OF_HAND: f64 = 0.86;

/// How many sides round the palm up close.
const PALM_SIDES: usize = 12;

/// Where each ring of the palm lies along it, as a share of the way from the top of the palm
/// inside the wrist down to the knuckles.
const PALM_RINGS: [f64; 5] = [0.0, 0.2, 0.45, 0.7, 1.0];

/// A palm's own lengths, in metres, for a hand of one size.
pub(super) struct Palm {
  /// Wrist crease to the knuckle line.
  pub(super) length: f64,
  /// Across the knuckles.
  pub(super) width: f64,
  /// Front to back.
  pub(super) depth: f64,
}

impl Palm {
  /// The palm of a hand of `size`.
  pub(super) fn of(size: HandSize) -> Self {
    Self {
      length: size.palm(),
      width: size.width,
      depth: size.depth(),
    }
  }

  /// Where each of the palm's rings lies, as its height above the wrist crease and how far
  /// down the palm it is, in metres: the top laps over the arm's wrist.
  fn rings(&self) -> Vec<(f64, f64)> {
    let reach = self.length + WRIST_LAP;

    PALM_RINGS
      .iter()
      .map(|&share| (WRIST_LAP - share * reach, share * reach))
      .collect()
  }

  /// Half the palm's width across, `down` metres below the wrist crease: it widens from the
  /// wrist to the knuckles.
  fn half_width(&self, down: f64) -> f64 {
    let share = (down / self.length).clamp(0.0, 1.0);

    self.width * (WRIST_NARROWNESS + (1.0 - WRIST_NARROWNESS) * share.sqrt()) / 2.0
  }

  /// Half the palm's thickness front to back, `down` metres below the wrist crease.
  fn half_depth(&self, down: f64) -> f64 {
    let share = (down / self.length).clamp(0.0, 1.0);

    self.depth * (HEEL_FULLNESS - (HEEL_FULLNESS - 1.0) * share) / 2.0
  }
}

/// Adds the palm: the body of it with the hollow of the palm, its padded heel, and the
/// darker back of the hand.
pub(super) fn add_palm(mesh: &mut LifeMesh, detail: &Detail, side: f64, palm: &Palm, hung: Hung) {
  let count = detail.sides(PALM_SIDES);
  let mut shape = Shape::new();
  let mut starts = Vec::with_capacity(PALM_RINGS.len());

  let heights = palm.rings();

  for &(up, down) in &heights {
    starts.push(shape.points.len());

    for step in 0..count {
      let angle = TAU * real(step) / real(count);

      shape.point(ring_point(
        up,
        palm.half_width(down),
        palm.half_depth(down),
        angle,
      ));
    }
  }

  let corner = |ring: usize, step: usize| {
    let first = u32::try_from(starts[ring]).unwrap_or(u32::MAX);

    first + u32::try_from(step % count).unwrap_or(0)
  };

  for ring in 0..heights.len() - 1 {
    for step in 0..count {
      shape.quad(
        corner(ring, step),
        corner(ring, step + 1),
        corner(ring + 1, step + 1),
        corner(ring + 1, step),
      );
    }
  }

  // Both ends are closed: the top inside the arm's wrist, the bottom under the fingers.
  let last = heights.len() - 1;

  for (ring, turn) in [(0, true), (last, false)] {
    let middle = shape.point(Vec3::new(0.0, heights[ring].0, 0.0));

    for step in 0..count {
      if turn {
        shape.triangle(middle, corner(ring, step + 1), corner(ring, step));
      } else {
        shape.triangle(middle, corner(ring, step), corner(ring, step + 1));
      }
    }
  }

  let (half_width, length) = (palm.width / 2.0, palm.length);
  let cupped = shape.bent(|point| {
    let across = (point.x / half_width).clamp(-1.0, 1.0);
    let down = ((-point.y) / length).clamp(0.0, 1.0);
    let cup = (1.0 - across * across) * (1.0 - (down * 2.0 - 1.0).abs());

    if point.z > 0.0 {
      Vec3::new(point.x, point.y, point.z - PALM_HOLLOW * cup)
    } else {
      point
    }
  });

  mesh.add(&put(cupped, side), &skin(), Shading::Round, hung);

  // The padded heel of the hand, fuller on the little finger's side.
  let heel = Vec3::new(-palm.width * 0.12, -palm.length * 0.2, palm.depth * 0.2);

  mesh.add(
    &put(
      egg(
        detail,
        heel,
        Vec3::new(palm.width * 0.34, palm.length * 0.3, palm.depth * 0.45),
        1,
      ),
      side,
    ),
    &skin(),
    Shading::Round,
    hung,
  );

  // The back of the hand: the swell of its bones, a touch darker than the palm, standing
  // a few millimetres proud of it.
  let back = Vec3::new(0.0, -palm.length * 0.55, -palm.depth * 0.3);

  mesh.add(
    &put(
      egg(
        detail,
        back,
        Vec3::new(palm.width * 0.40, palm.length * 0.6, palm.depth * 0.45),
        1,
      ),
      side,
    ),
    &skin().toned(BACK_OF_HAND),
    Shading::Round,
    hung,
  );
}

/// One point of a ring of the palm: across by `half_width` and out by `half_depth`, squared
/// off by [`PALM_SQUARENESS`] so that the ring is a rounded rectangle, not an oval.
fn ring_point(up: f64, half_width: f64, half_depth: f64, angle: f64) -> Vec3 {
  let round = 2.0 / PALM_SQUARENESS;
  let (sine, cosine) = angle.sin_cos();

  Vec3::new(
    half_width * cosine.signum() * cosine.abs().powf(round),
    up,
    half_depth * sine.signum() * sine.abs().powf(round),
  )
}
