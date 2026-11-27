//! A round hay rick with a thatched top.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::Kit;
use crate::landmark::palette::STRAW;

/// The rick's outline: (radius, height) in metres. A round rick of about five tons:
/// 15 ft across at the foot, built outward to the eaves at 9 ft so the rain drips
/// clear, then roofed to a point at 18 ft.
const OUTLINE: [(f64, f64); 7] = [
  (2.2, 0.0),
  (2.35, 0.9),
  (2.6, 2.7),
  (2.45, 2.95),
  (1.5, 4.3),
  (0.45, 5.3),
  (0.0, 5.55),
];

/// The rick's outline as it is drawn on the horizon: its foot, its eaves, its roof's
/// waist and its point, each a twentieth wider to make up for the few flat sides.
const HORIZON: [(f64, f64); 4] = [(2.3, 0.0), (2.72, 2.75), (1.57, 4.3), (0.0, 5.55)];

/// How many sides the rick has up close, and how many times each stretch of its
/// outline is cut.
const CUTS: (usize, usize) = (48, 4);

/// How far the rick's surface is out of true, as a share of its radius: hay is raked
/// down smooth but never even.
const SHAGGY: f64 = 0.035;

/// Colour of weathered hay: straw gone grey-gold in the sun and rain.
const HAY: [u8; 3] = [0xb8, 0xa2, 0x60];

/// How many loose wisps hang from the rick up close, and a wisp's length and width in
/// metres.
const WISPS: (usize, f64, f64) = (1_400, 0.35, 0.03);

/// Seed of the rick's surface. Any fixed number serves.
const SEED: u32 = 7_802;

/// The radius of the rick at a height, in metres.
fn radius_at(height: f64) -> f64 {
  OUTLINE
    .windows(2)
    .find(|pair| height <= pair[1].1)
    .map_or(0.0, |pair| {
      pair[0].0 + (pair[1].0 - pair[0].0) * (height - pair[0].1) / (pair[1].1 - pair[0].1)
    })
}

/// Builds the rick.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let hay = Paint::new(HAY, Surface::Thatch).mottled(0.1).shaded(0.25);
  let cuts = if kit.is_close() { kit.bands(CUTS.1) } else { 1 };
  let mut profile: Vec<(f64, f64)> = Vec::new();

  for pair in OUTLINE.windows(2) {
    for cut in 0..cuts {
      let share = real(cut) / real(cuts);

      profile.push((
        pair[0].0 + (pair[1].0 - pair[0].0) * share,
        pair[0].1 + (pair[1].1 - pair[0].1) * share,
      ));
    }
  }

  profile.push((0.0, 5.55));

  if kit.is_horizon() {
    profile = HORIZON.to_vec();
  }

  kit.collide(Collider::round(0.0, 0.0, 2.3, 2.7));

  let shape = kit.turned(&profile, CUTS.0);
  let shape = if kit.is_close() {
    shape.roughened(Vec3::Y * 2.0, SHAGGY, SEED)
  } else {
    shape
  };

  kit.add(&shape, &hay, Shading::Round);

  if !kit.is_close() {
    return kit.finish();
  }

  kit.blades(
    WISPS.0,
    (WISPS.1, WISPS.2),
    |chance| {
      let height = chance.between(0.0, 5.0);
      let turn = chance.angle();
      let out = radius_at(height) * 0.97;

      Vec3::new(out * turn.cos(), height, out * turn.sin())
    },
    &Paint::new(STRAW, Surface::Thatch).blown(Wind::Even(0.3)),
    SEED,
  );
  kit.finish()
}
