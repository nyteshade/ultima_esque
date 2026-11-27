//! A heap of loose hay.

use crate::math::Vec3;
use crate::mesh::{Shading, Wind};
use crate::shape::{lathe, ribbon, scatter};

use super::super::kit::Kit;
use super::super::palette::straw;
use super::super::piece::Piece;
use super::super::piece_extent::{HAY_HEIGHT, HAY_RADIUS};

/// The heap's outline as (share of its radius, share of its height): spread at the
/// foot, rounded on top.
const OUTLINE: [(f64, f64); 9] = [
  (0.9, 0.0),
  (0.96, 0.07),
  (0.93, 0.2),
  (0.84, 0.38),
  (0.72, 0.56),
  (0.56, 0.74),
  (0.38, 0.88),
  (0.18, 0.97),
  (0.0, 1.0),
];

/// Sides of the heap up close.
const SIDES: usize = 26;

/// How far the heap's surface is pushed in here and there, as a share of its radius:
/// forkfuls, not a smooth dome. Only ever inward, so the heap keeps to its room.
const TOUSLE: f64 = 0.14;

/// The seed the heap's tousling comes from. Any fixed number serves.
const SEED: u32 = 613;

/// How many wisps of hay stick out of the heap up close.
const WISPS: usize = 110;

/// Length of a wisp, in metres.
const WISP_LENGTH: f64 = 0.14;

/// Half the width of a wisp, in metres.
const WISP_HALF_WIDTH: f64 = 0.012;

/// The golden angle, in radians: turning by it each time spreads the wisps evenly.
const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;

/// How much of the wind a wisp of hay feels.
const WISP_WIND: f64 = 0.3;

/// A rounded heap of loose hay with wisps sticking out of it.
pub(in crate::furniture) fn hay_pile(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &straw());

    return;
  }

  let profile: Vec<(f64, f64)> = OUTLINE
    .iter()
    .map(|&(out, up)| (out * HAY_RADIUS, up * HAY_HEIGHT))
    .collect();
  let heap = lathe(&profile, kit.round_sides(SIDES, HAY_RADIUS)).bent(|point| {
    let inward = 1.0 - TOUSLE * (1.0 + scatter(point, SEED)) / 2.0;

    Vec3::new(point.x * inward, point.y, point.z * inward)
  });

  kit.solid(heap, &straw(), Shading::Round);

  if !kit.shows(WISP_HALF_WIDTH * 2.0) {
    return;
  }

  for wisp in 0..kit.detail.count(WISPS) {
    let share = (crate::number::real(wisp) + 0.5) / crate::number::real(WISPS) * WISPS_UP_TO;
    let angle = GOLDEN_ANGLE * crate::number::real(wisp);
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    // Root each wisp just under the heap's surface and point it out and up, no further
    // out than the heap's room allows.
    let reach = surface_share(share) * HAY_RADIUS * (1.0 - TOUSLE);
    let outward = ((HAY_RADIUS - reach) / WISP_LENGTH).clamp(0.0, WISP_OUT);
    let along = (out * outward + Vec3::Y * (1.0 - outward * outward).sqrt()) * WISP_LENGTH;
    let root = out * reach + Vec3::Y * (HAY_HEIGHT * share);
    let aside = Vec3::Y.cross(out) * WISP_HALF_WIDTH;

    kit.sheet(
      ribbon(&[(root, aside), (root + along, aside * WISP_TIP)]),
      &straw().blown(Wind::Even(WISP_WIND)),
      Shading::Flat,
    );
  }
}

/// The heap's radius at a share of its height, as a share of its full radius: read off
/// [`OUTLINE`], straight between its points.
fn surface_share(height: f64) -> f64 {
  for pair in OUTLINE.windows(2) {
    let [(low_out, low_up), (high_out, high_up)] = [pair[0], pair[1]];

    if height <= high_up && high_up > low_up {
      return low_out
        + (high_out - low_out) * ((height - low_up) / (high_up - low_up)).clamp(0.0, 1.0);
    }
  }

  0.0
}

/// The share of the heap's height wisps are rooted over: a wisp's length short of the
/// top, so none stands above the heap's room.
const WISPS_UP_TO: f64 = 0.75;

/// The most a wisp points outward, as a share of its length; the rest of it points up.
const WISP_OUT: f64 = 0.75;

/// How wide a wisp's tip is beside its root.
const WISP_TIP: f64 = 0.3;
