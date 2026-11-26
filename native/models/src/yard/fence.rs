//! A post-and-rail fence.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::scatter;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{POST_BROWN, RAIL_BROWN};

/// The most the posts stand apart, in metres. Same value as in
/// `renderer/interiors/yard/fence.js`: a riven rail is cut about 2 m long.
const BAY: f64 = 2.0;

/// Side of a post, in metres. Same value as in fence.js.
const POST: f64 = 0.14;

/// Height of a post, in metres. Same value as in fence.js: waist height.
const POST_HEIGHT: f64 = 1.1;

/// Heights of the middles of the rails, in metres. The upper two are from fence.js; the
/// lowest keeps a lamb in.
const RAILS: [f64; 3] = [0.9, 0.55, 0.22];

/// Height and thickness of a rail, in metres. Same values as in fence.js.
const RAIL: (f64, f64) = (0.1, 0.06);

/// How far a rail's end hangs out of true, at most, in metres: riven rails are never
/// straight.
const WANDER: f64 = 0.03;

/// Seed of the rails' wander. Any fixed number serves.
const SEED: u32 = 6_007;

/// Builds a fence `length` metres long, running along x.
pub(super) fn build(length: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let rail = Paint::new(RAIL_BROWN, Surface::Wood);
  let bays = whole((length / BAY).ceil()).max(1);
  // The end posts stand inside the length, their outer faces on its ends.
  let run = (length - POST).max(0.0);
  let post_at = |at: usize| run * (real(at) / real(bays) - 0.5);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    length / 2.0,
    POST / 2.0,
    POST_HEIGHT,
  ));

  if !kit.is_close() {
    for height in RAILS.into_iter().take(if kit.is_horizon() { 1 } else { 2 }) {
      kit.boxed(
        [length, RAIL.0, RAIL.1],
        Vec3::Y * (height - RAIL.0 / 2.0),
        &rail,
      );
    }

    if !kit.is_horizon() {
      for at in [0, bays] {
        kit.boxed([POST, POST_HEIGHT, POST], Vec3::X * post_at(at), &post);
      }
    }

    return kit.finish();
  }

  for at in 0..=bays {
    kit.boxed([POST, POST_HEIGHT, POST], Vec3::X * post_at(at), &post);
  }

  for bay in 0..bays {
    for (level, height) in RAILS.into_iter().enumerate() {
      let end = |at: usize| {
        let place = Vec3::new(post_at(at), height, 0.0);
        let level = u32::try_from(level).unwrap_or(0);

        place + Vec3::Y * (scatter(place + Vec3::Z * real(bay), SEED + level) * WANDER)
      };

      kit.beam(end(bay), end(bay + 1), RAIL.1, RAIL.0, &rail);
    }
  }

  kit.finish()
}
