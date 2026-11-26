//! A clipped hedge.

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{Lattice, quad_sheet, scatter};

use crate::landmark::kit::Kit;
use crate::landmark::palette::HEDGE_GREEN;

/// Height of the hedge, in metres. Same value as in
/// `renderer/interiors/yard/hedge.js` (a 1.0 m body under a 0.22 m cap): chest height,
/// to see over and not step over.
const HEIGHT: f64 = 1.2;

/// How far apart the hedge's surface is given a point, up close, in metres: each can
/// then be clipped a little unevenly.
const GRAIN: f64 = 0.4;

/// How far a point of the surface is clipped back from true, at most, in metres.
const UNEVEN: f64 = 0.07;

/// How far the top edges are rounded in, in metres: shears do not leave an arris.
const ROUNDING: f64 = 0.12;

/// How many leaves stand proud of each square metre of the hedge's faces, up close.
const LEAVES_PER_SQUARE_METRE: f64 = 22.0;

/// The most leaves any one hedge is given up close: a long hedge is still a hedge.
const MOST_LEAVES: usize = 1_600;

/// How near a face a point of the grid must be to count as on it, in metres: far under
/// the grid's spacing.
const SURFACE_SLACK: f64 = 1e-6;

/// The most a face is clipped back, as a share of half the hedge's size that way, so a
/// thin hedge keeps some thickness.
const MOST_CLIP_SHARE: f64 = 0.5;

/// Side of one leaf, in metres: a privet or box sprig seen as one blade.
const LEAF: f64 = 0.07;

/// How much darker the foot of the hedge is than its top, 0–1. Same value as `shade`
/// in hedge.js.
const SHADE: f64 = 0.35;

/// How much of the wind the outer leaves take, 0–1: a clipped hedge only shivers.
const LEAF_WIND: f64 = 0.25;

/// Colour of the new growth on the outside. Same value as the cap in hedge.js.
const NEW_GROWTH: [u8; 3] = [0x4f, 0x7d, 0x3c];

/// Seed of the leaves and the clipping. Any fixed number serves.
const SEED: u32 = 9_011;

/// Evenly spaced breakpoints from `-half` to `half`, about `grain` apart.
fn breaks(half: f64, grain: f64) -> Vec<f64> {
  let cells = whole((half * 2.0 / grain).ceil()).max(1);

  (0..=cells)
    .map(|at| half * (2.0 * real(at) / real(cells) - 1.0))
    .collect()
}

/// Builds a hedge `width` by `depth` metres.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let body = Paint::new(HEDGE_GREEN, Surface::Leaf).shaded(SHADE);
  let (half_width, half_depth) = (width / 2.0, depth / 2.0);

  kit.collide(Collider::rect(0.0, 0.0, half_width, half_depth, HEIGHT));

  if !kit.is_close() {
    kit.boxed([width, HEIGHT, depth], Vec3::ZERO, &body);

    return kit.finish();
  }

  let grain = GRAIN * detail.spread().sqrt();
  let heights = breaks(HEIGHT / 2.0, grain)
    .iter()
    .map(|y| y + HEIGHT / 2.0)
    .collect::<Vec<_>>();
  let mut lattice = Lattice::new(
    &breaks(half_width, grain),
    &heights,
    &breaks(half_depth, grain),
  );

  lattice.fill(
    (-half_width, half_width),
    (0.0, HEIGHT),
    (-half_depth, half_depth),
  );

  let skin = lattice.skin(|x, y, z| {
    let point = Vec3::new(x, y, z);

    if y <= 0.0 {
      return point;
    }

    // Clip every point back a little and round the top edges in, never outward: the
    // hedge stays inside the size it was asked for.
    let on_top = y >= HEIGHT - SURFACE_SLACK;
    let clip = |seed: u32| UNEVEN * (1.0 + scatter(point, seed)) / 2.0;
    let rounding = if on_top { ROUNDING } else { 0.0 };
    let pull = |part: f64, half: f64| {
      if part.abs() >= half - SURFACE_SLACK {
        part - part.signum() * (clip(SEED) + rounding).min(half * MOST_CLIP_SHARE)
      } else {
        part
      }
    };
    let on_side = x.abs() >= half_width - SURFACE_SLACK || z.abs() >= half_depth - SURFACE_SLACK;
    let drop = if on_top {
      clip(SEED + 1) + if on_side { ROUNDING / 2.0 } else { 0.0 }
    } else {
      0.0
    };

    Vec3::new(pull(x, half_width), y - drop, pull(z, half_depth))
  });

  kit.add(&skin.shape_of(|_| true), &body, Shading::Round);

  let faces = 2.0 * HEIGHT * (width + depth) + width * depth;
  let leaves = detail.count(whole(faces * LEAVES_PER_SQUARE_METRE).min(MOST_LEAVES));
  let leaf = Paint::new(NEW_GROWTH, Surface::Leaf).blown(Wind::Even(LEAF_WIND));
  let size = LEAF * detail.spread().sqrt();
  let mut rng = Mulberry32::new(SEED);

  for _ in 0..leaves {
    // A point on the top or on one of the four sides, in proportion to their areas.
    let pick = rng.next_f64() * faces;
    let (along, up) = (rng.next_f64() * 2.0 - 1.0, rng.next_f64());
    let inset = UNEVEN / 2.0;
    let (at, out) = if pick < width * depth {
      (
        Vec3::new(
          along * (half_width - inset),
          HEIGHT - inset,
          (up * 2.0 - 1.0) * (half_depth - inset),
        ),
        Vec3::Y,
      )
    } else if pick < width * depth + 2.0 * HEIGHT * width {
      let side = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };

      (
        Vec3::new(
          along * (half_width - inset),
          up * (HEIGHT - inset),
          side * (half_depth - inset),
        ),
        Vec3::Z * side,
      )
    } else {
      let side = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };

      (
        Vec3::new(
          side * (half_width - inset),
          up * (HEIGHT - inset),
          along * (half_depth - inset),
        ),
        Vec3::X * side,
      )
    };
    let across = out
      .any_square()
      .turned_about(out, rng.next_f64() * std::f64::consts::PI)
      * size;

    kit.sheet(
      &quad_sheet(at, across, out * size + across.cross(out) * (size / 2.0)),
      &leaf,
    );
  }

  kit.finish()
}
