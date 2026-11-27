//! A weeper: a small hooded mourner carved standing in a niche of a tomb chest.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::ball;

use super::super::super::form::Ring;
use super::super::super::kit::Kit;
use super::canon::{CHIN, HEADS, SHOULDER_HALF, SHOULDERS};

/// The mourner's robe as cross-sections from the hem up, each (height as a share of
/// the figure's, half-width and half-depth in heads): a hem that spreads on the
/// ground, the fall of a heavy gown, the shoulders under a hood's cape, and the neck.
const ROBE: [(f64, f64, f64); 5] = [
  (0.0, 1.05, 0.6),
  (0.35, 0.8, 0.5),
  (0.62, 0.72, 0.48),
  (0.8, SHOULDER_HALF, 0.5),
  (0.86, 0.4, 0.38),
];

/// How much larger than the bare head the hooded head is carved.
const HOOD: f64 = 1.2;

/// The hands folded at the breast: their height as a share of the figure's, and the
/// half-width, half-height and half-depth of the two together, in heads.
const HANDS: (f64, [f64; 3]) = (0.62, [0.3, 0.22, 0.22]);

/// Sides of the robe's cross-sections up close.
const SIDES: usize = 10;

/// How many times the head's ball is cut finer, up close.
const HEAD_CUTS: u32 = 1;

/// A mourner `height` metres tall of `paint`, standing at `at` with its back along
/// `back` (one metre long): a gown to the ground, hands folded, and a hooded head bowed
/// a little.
pub(super) fn weeper(kit: &mut Kit, paint: &Paint, at: Vec3, back: Vec3, height: f64) {
  let head = height / HEADS;
  let across = back.cross(Vec3::Y);
  let rings: Vec<Ring> = ROBE
    .iter()
    .map(|&(up, half_width, half_depth)| Ring {
      center: at + Vec3::Y * (height * up),
      across: across * (half_width * head),
      up: back * (half_depth * head),
    })
    .collect();

  kit.body(paint, &rings, SIDES);

  // The head and hands are carved only up close: across a chapel a weeper is its gown.
  if !kit.detail.is_near() {
    return;
  }

  // The head sits a chin's length above the shoulders, bowed forward by a quarter.
  let crown = height * (1.0 - (SHOULDERS - CHIN) / HEADS);
  let bowed = back * (-head / 4.0);

  kit.solid(
    ball(head * HOOD / 2.0, kit.detail.cuts(HEAD_CUTS))
      .moved(at + Vec3::Y * (crown - head * HOOD / 2.0) + bowed),
    paint,
    Shading::Round,
  );

  let [half_width, half_height, half_depth] = HANDS.1.map(|part| part * head);
  let breast = at + Vec3::Y * (height * HANDS.0) - back * (ROBE[2].2 * head);

  kit.body(
    paint,
    &[
      Ring::tip(breast - Vec3::Y * half_height),
      Ring {
        center: breast,
        across: across * half_width,
        up: back * half_depth,
      },
      Ring::tip(breast + Vec3::Y * half_height),
    ],
    SIDES,
  );
}
