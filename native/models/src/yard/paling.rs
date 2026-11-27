//! A paling fence: pointed pales nailed to two rails between posts.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::prism;

use crate::landmark::kit::{Chance, Kit};
use crate::landmark::palette::{BOARD_BROWN, POST_BROWN, RAIL_BROWN};

/// Width and thickness of a pale, in metres: 3 in by three-quarters, cleft oak.
const PALE: (f64, f64) = (0.075, 0.02);

/// Gap between two pales, in metres: 2 in, too narrow for a hen.
const GAP: f64 = 0.05;

/// Height of a pale to its point, in metres, and the height of the point itself.
/// A garden paling is 4 ft high.
const HEIGHT: (f64, f64) = (1.2, 0.07);

/// How far above the ground the pales' feet are, in metres, clear of the wet.
const CLEAR: f64 = 0.05;

/// Heights of the two rails' middles, in metres, and a rail's height and thickness.
const RAILS: ([f64; 2], f64, f64) = ([0.35, 0.95], 0.07, 0.045);

/// The most the posts stand apart, in metres: an 8 ft rail.
const BAY: f64 = 2.4;

/// Side and height of a post, in metres.
const POST: (f64, f64) = (0.1, 1.25);

/// How many pieces each slope of a pale's pointed top is cut in up close.
const SHOULDERS: usize = 2;

/// How far a pale's top is above or below the line, at most, in metres.
const UNEVEN: f64 = 0.02;

/// Seed of the pales' unevenness. Any fixed number serves.
const SEED: u32 = 7_502;

/// How many times wider the pales and the gaps are drawn at a level, so that the fence
/// covers the same share of what is behind it with fewer pieces.
fn coarser(lod: Lod) -> f64 {
  match lod {
    Lod::Near | Lod::Middle => 1.0,
    Lod::Far => 4.0,
    Lod::Horizon => 16.0,
  }
}

/// Builds a paling fence `length` metres long, running along x, its pales on the south
/// side of the rails.
pub(super) fn build(length: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let pale = Paint::new(BOARD_BROWN, Surface::Wood);
  let rail = Paint::new(RAIL_BROWN, Surface::Wood);
  let wider = coarser(detail.lod);
  let count = whole(length / ((PALE.0 + GAP) * wider)).max(1);
  let pitch = length / real(count);
  let width = pitch * PALE.0 / (PALE.0 + GAP);
  let front = RAILS.2 / 2.0 + PALE.1 / 2.0;
  let mut chance = Chance::new(SEED, 0);

  kit.collide(Collider::rect(
    0.0,
    0.0,
    length / 2.0,
    POST.0 / 2.0,
    HEIGHT.0,
  ));

  // How many pieces each slope of a pale's pointed top is cut in: one is a plain point,
  // more give it the rounded shoulders of a pale shaved with a drawknife.
  let shoulders = if kit.is_horizon() {
    0
  } else {
    kit.bands(SHOULDERS)
  };
  // On the horizon the pales are drawn as deep as the whole fence, rails and all.
  let deep = if kit.is_horizon() {
    RAILS.2 + PALE.1
  } else {
    PALE.1
  };

  for at in 0..count {
    let x = (real(at) + 0.5) * pitch - length / 2.0;
    let top = HEIGHT.0
      + if kit.is_close() {
        chance.about(UNEVEN)
      } else {
        0.0
      };
    let half = width / 2.0;
    let mut section = vec![(-half, CLEAR), (half, CLEAR)];

    for piece in 0..shoulders {
      let share = real(piece) / real(shoulders);

      section.push((half * (1.0 - share * share), top - HEIGHT.1 * (1.0 - share)));
    }

    if kit.is_horizon() {
      section.push((half, top));
      section.push((-half, top));
    } else {
      section.push((0.0, top));
    }

    for piece in (0..shoulders).rev() {
      let share = real(piece) / real(shoulders);

      section.push((
        -half * (1.0 - share * share),
        top - HEIGHT.1 * (1.0 - share),
      ));
    }

    // A prism carried along -z has its side axis along +x.
    let shape = prism(
      &section,
      Vec3::new(x, 0.0, front + deep / 2.0),
      Vec3::new(x, 0.0, front - deep / 2.0),
      Vec3::Y,
    );

    kit.add(&shape, &pale.toned(chance.tone(0.12)), Shading::Flat);
  }

  if kit.is_horizon() {
    kit.boxed(
      [length, RAILS.1, RAILS.2 + PALE.1],
      Vec3::new(0.0, RAILS.0[1] - RAILS.1 / 2.0, PALE.1 / 2.0),
      &rail,
    );

    return kit.finish();
  }

  for height in RAILS.0 {
    kit.boxed(
      [length, RAILS.1, RAILS.2],
      Vec3::Y * (height - RAILS.1 / 2.0),
      &rail,
    );
  }

  let bays = whole((length / BAY).ceil()).max(1);

  for at in 0..=bays {
    kit.timber_at(
      [POST.0, POST.1, POST.0],
      Vec3::new(
        (length - POST.0) * (real(at) / real(bays) - 0.5),
        0.0,
        -RAILS.2 / 2.0 - POST.0 / 2.0,
      ),
      &Paint::new(POST_BROWN, Surface::Wood),
    );
  }

  kit.finish()
}
