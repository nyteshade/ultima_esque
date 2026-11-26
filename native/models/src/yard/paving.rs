//! A stretch of paving.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Model;
use crate::number::{real, whole};
use crate::shape::scatter;

use crate::landmark::kit::Kit;

/// Side of a paving flag, in metres. Flags are cut 0.6 to 0.9 m; the browser version's
/// (`renderer/interiors/yard/paving.js`) were 1.6 m, each as big as a door.
const FLAG: f64 = 0.8;

/// The most flags one stretch is laid from up close. A town's high street is over a
/// thousand flags; past this they are cut larger instead, to hold the cost.
const MOST_FLAGS: f64 = 1_500.0;

/// Width of the joint between flags, in metres. Same value as in paving.js.
const JOINT: f64 = 0.05;

/// Height of a flag's top above the ground, in metres. Same value as in paving.js: a
/// lip a foot does not catch on.
const TOP: f64 = 0.06;

/// How far below that a worn flag's top may lie, in metres.
const WEAR: f64 = 0.015;

/// Thickness of the bed the flags lie on, in metres. Same value as in paving.js.
const BED: f64 = 0.02;

/// Colour of the bed. Same value as in paving.js.
const BED_COLOR: [u8; 3] = [0x6f, 0x69, 0x5c];

/// How dim the most worn flag is, as a share of the colour. Same value as in paving.js.
const DIMMEST: f64 = 0.86;

/// How much brighter the least worn flag is than the dimmest, as a share. Same value as
/// in paving.js.
const BRIGHTER: f64 = 0.24;

/// Seed of the flags' wear. Any fixed number serves.
const SEED: u32 = 4_409;

/// Builds paving `width` by `depth` metres in stones of colour `color`.
pub(super) fn build(width: f64, depth: f64, color: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(color, Surface::Stone);

  if !kit.is_close() {
    let middle = DIMMEST + BRIGHTER / 2.0;

    kit.boxed([width, TOP, depth], Vec3::ZERO, &stone.toned(middle));

    return kit.finish();
  }

  // Larger flags where there would be too many, and larger again from the middle
  // distance, where a joint is too fine to see.
  let fitted = FLAG.max((width * depth / MOST_FLAGS).sqrt());
  let side = fitted
    * if detail.lod == Lod::Middle {
      detail.spread()
    } else {
      1.0
    };
  let courses = whole((depth / side).round()).max(1);
  let across = whole((width / side).round()).max(1);
  let (deep, wide) = (depth / real(courses), width / real(across));

  kit.boxed(
    [width, BED, depth],
    Vec3::ZERO,
    &Paint::new(BED_COLOR, Surface::Earth),
  );

  for course in 0..courses {
    // Every other course is shifted half a flag, so the joints break.
    let shift = if course % 2 == 0 { 0.0 } else { wide / 2.0 };

    for flag in 0..=across {
      let left = (-width / 2.0).max(-width / 2.0 + (real(flag) - 1.0) * wide + shift);
      let right = (width / 2.0).min(-width / 2.0 + real(flag) * wide + shift);

      if right - left < JOINT * 2.0 {
        continue;
      }

      let base = Vec3::new(
        (left + right) / 2.0,
        BED,
        -depth / 2.0 + (real(course) + 0.5) * deep,
      );
      let worn = (1.0 + scatter(base, SEED)) / 2.0;

      kit.boxed(
        [right - left - JOINT, TOP - BED - WEAR * worn, deep - JOINT],
        base,
        &stone.toned(DIMMEST + BRIGHTER * (1.0 - worn)),
      );
    }
  }

  kit.finish()
}
