//! A post-and-rail fence of cleft oak: riven rails tapered into morticed posts and
//! pegged.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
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

/// How far a post leans out of plumb, at most, as a share of its height: frost and
/// cattle shift every post a little.
const LEAN: f64 = 0.025;

/// Radius and length of the oak peg through each joint, in metres.
const PEG: (f64, f64) = (0.009, 0.15);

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

  if kit.is_horizon() {
    // The posts between the ends are too thin to stand alone at this distance; what
    // they cover is shared out among the rails, so the fence is neither thinner nor
    // lower than it was.
    let rails = real(RAILS.len()) * length * RAIL.0;
    let posts = real(bays.saturating_sub(1)) * POST * (POST_HEIGHT - real(RAILS.len()) * RAIL.0);
    let fuller = 1.0 + posts / rails;

    for height in RAILS {
      kit.boxed(
        [length - POST, RAIL.0 * fuller, RAIL.1],
        Vec3::Y * (height - RAIL.0 * fuller / 2.0),
        &rail,
      );
    }

    for at in [0, bays] {
      kit.boxed([POST, POST_HEIGHT, POST], Vec3::X * post_at(at), &post);
    }

    return kit.finish();
  }

  let mut chance = Chance::new(SEED, 0);

  for at in 0..=bays {
    let foot = Vec3::X * post_at(at);

    if kit.is_near() {
      let top = foot + Vec3::new(chance.about(LEAN), 1.0, chance.about(LEAN)) * POST_HEIGHT;

      kit.beam(
        foot,
        Vec3::new(top.x, POST_HEIGHT, top.z),
        POST,
        POST,
        &post.toned(chance.tone(0.1)),
      );
    } else {
      kit.boxed([POST, POST_HEIGHT, POST], foot, &post);
    }
  }

  for bay in 0..bays {
    for height in RAILS {
      let mut end = |at: usize| {
        Vec3::new(
          post_at(at),
          height + chance.about(WANDER),
          chance.about(WANDER / 2.0),
        )
      };
      let (from, to) = (end(bay), end(bay + 1));

      kit.beam(from, to, RAIL.1, RAIL.0, &rail.toned(chance.tone(0.1)));

      if kit.is_near() {
        for joint in [from, to].map(|end| Vec3::new(end.x, end.y, 0.0)) {
          kit.rod(
            (joint - Vec3::Z * (PEG.1 / 2.0), PEG.0),
            (joint + Vec3::Z * (PEG.1 / 2.0), PEG.0),
            THIN_SIDES,
            &rail,
          );
        }
      }
    }
  }

  kit.finish()
}
