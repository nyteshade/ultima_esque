//! A bar counter: a plank top on a panelled front, with a shelf of mugs behind.

use crate::math::Vec3;
use crate::model::MarkerKind;
use crate::number::{nearest, real};

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, mixed, wood};
use super::super::piece::Piece;
use super::super::piece_extent::COUNTER_HEIGHT;
use super::super::wares::{jug, mug};

/// Depth of the counter's top, in metres: 0.65, an arm's reach across with a hand's
/// overhang for the drinker's knees.
const DEPTH: f64 = 0.65;

/// Thickness of the top, in metres: two-inch oak, to take a dropped cask.
const TOP: f64 = 0.05;

/// Width of one plank of the top, in metres.
const PLANK: f64 = 0.22;

/// How far the top overhangs the front, in metres.
const OVERHANG: f64 = 0.06;

/// How far the top overhangs each end, in metres.
const END_OVERHANG: f64 = 0.03;

/// Thickness of the front's and the ends' boards, in metres.
const BOARD: f64 = 0.025;

/// Width of the stiles and rails that frame the front's panels, in metres.
const FRAME: f64 = 0.09;

/// How far the frame stands proud of its panels, in metres.
const PROUD: f64 = 0.015;

/// The width a panel of the front is made near to, in metres.
const PANEL: f64 = 0.6;

/// Height of the plinth the front stands on, in metres: a kick board.
const PLINTH: f64 = 0.09;

/// Height of the shelf behind the counter, in metres: where the keeper's hand falls.
const SHELF_HEIGHT: f64 = 0.5;

/// How far apart the mugs stand on the shelf, in metres.
const MUG_PITCH: f64 = 0.13;

/// Every how many mugs a jug stands on the shelf in a mug's place.
const JUG_EVERY: usize = 5;

/// How far behind the counter the keeper stands, in metres.
const POST_BEHIND: f64 = 0.4;

/// The room a bar counter `width` metres long takes.
pub(in crate::furniture) fn bar_counter_extent(width: f64) -> Extent {
  Extent::floor(width, DEPTH, COUNTER_HEIGHT)
}

/// A bar counter `width` metres long, served from its north side: a plank top at
/// elbow height, a front of framed panels on a plinth, boarded ends, and behind it an
/// open shelf of mugs and jugs.
pub(in crate::furniture) fn bar_counter(kit: &mut Kit, piece: &Piece, width: f64) {
  kit.mark(
    MarkerKind::Post,
    Vec3::new(0.0, 0.0, -DEPTH / 2.0 - POST_BEHIND),
  );

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let under = COUNTER_HEIGHT - TOP;
  let body = width - END_OVERHANG * 2.0;
  let front = DEPTH / 2.0 - OVERHANG;
  let body_depth = DEPTH - OVERHANG;

  kit.planks(
    &wood(),
    [width, TOP, DEPTH],
    Vec3::Y * under,
    Across::Z,
    PLANK,
  );
  kit.worn(
    &dark_wood(),
    [body, PLINTH, BOARD * 2.0],
    Vec3::new(0.0, 0.0, front - BOARD),
  );
  // The panels' field, then the frame laid over it.
  let panels = nearest(body / PANEL).max(1);
  let framed = kit.shows(FRAME);
  // Where the frame is too fine to build, the front is the one colour of panels and
  // frame together, by the share of it the frame covers.
  let stiles = FRAME * real(panels + 1) / body;
  let rails = FRAME * 2.0 / (under - PLINTH);
  let field = if framed {
    wood()
  } else {
    mixed(&wood(), &dark_wood(), stiles + rails * (1.0 - stiles))
  };

  kit.block(
    &field,
    [body, under - PLINTH, BOARD],
    Vec3::new(0.0, PLINTH, front - PROUD - BOARD / 2.0),
  );

  if framed {
    let frame_z = front - PROUD / 2.0;

    for stile in 0..=panels {
      let x = (body - FRAME) * (real(stile) / real(panels) - 0.5);

      kit.worn(
        &dark_wood(),
        [FRAME, under - PLINTH, PROUD],
        Vec3::new(x, PLINTH, frame_z),
      );
    }

    // The rails run between the stiles, as they are tenoned.
    for y in [PLINTH, under - FRAME] {
      for panel in 0..panels {
        let from = (body - FRAME) * (real(panel) / real(panels) - 0.5) + FRAME / 2.0;
        let to = (body - FRAME) * (real(panel + 1) / real(panels) - 0.5) - FRAME / 2.0;

        kit.worn(
          &dark_wood(),
          [to - from, FRAME, PROUD],
          Vec3::new((from + to) / 2.0, y, frame_z),
        );
      }
    }
  }

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [BOARD, under, body_depth],
      Vec3::new(side * (body - BOARD) / 2.0, 0.0, -OVERHANG / 2.0),
    );
  }

  let shelf = [body - BOARD * 2.0, BOARD, body_depth - BOARD * 2.0];
  let shelf_z = -OVERHANG / 2.0 - BOARD;

  kit.worn(&wood(), shelf, Vec3::new(0.0, SHELF_HEIGHT, shelf_z));

  let mugs = nearest(shelf[0] / MUG_PITCH).saturating_sub(1);

  for at in 0..mugs {
    let x = MUG_PITCH * (real(at) - real(mugs - 1) / 2.0);
    let on = Vec3::new(x, SHELF_HEIGHT + BOARD, shelf_z - shelf[2] / 4.0);

    if at % JUG_EVERY == JUG_EVERY / 2 {
      jug(kit, &earthenware(), on);
    } else {
      mug(kit, on);
    }
  }
}
