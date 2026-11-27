//! The four sails of a windmill.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::Model;
use crate::number::{real, whole};
use crate::shape::{block, cylinder, quad_sheet};

use super::kit::Kit;
use super::monument::MILL_SAIL_LENGTH;
use super::palette::{DARK_TIMBER, LINEN, POST_BROWN};

/// How many sails the mill has. Same value as in windmill.js.
const SAILS: usize = 4;

/// Width of a stock, the timber each sail is built on, in metres: a 6-inch whip.
const STOCK_WIDTH: f64 = 0.16;

/// Thickness of a stock front to back, in metres.
const STOCK_DEPTH: f64 = 0.14;

/// How far from the windshaft the sail's frame starts, in metres: the inner end of a
/// common sail is left bare so the miller can reach the stock from the ground.
const FRAME_START: f64 = 1.3;

/// Width of a sail's frame on the driving side of its stock, in metres. A common sail
/// is about a quarter as wide as it is long.
const FRAME_WIDTH: f64 = 1.9;

/// Width of the narrow leading board on the other side of the stock, in metres.
const LEADING_WIDTH: f64 = 0.35;

/// Spacing of the sail bars along the stock, up close, in metres: a foot, the usual
/// spacing of a common sail's bars.
const BAR_SPACING: f64 = 0.3;

/// Side of a sail bar and of the laths along the frame, in metres: inch-and-a-half
/// square.
const BAR_SIDE: f64 = 0.04;

/// How many laths run the length of each frame, the outer hemlath included.
const LATHS: usize = 3;

/// Radius of the hub the stocks cross in, in metres. Same value as in
/// `renderer/models/windmill.js`.
const HUB_RADIUS: f64 = 0.28;

/// Length of the hub front to back, in metres. Same value as in windmill.js.
const HUB_LENGTH: f64 = 0.3;

/// How many sides the hub has up close.
const HUB_SIDES: usize = 12;

/// How far behind the frame the cloth lies, in metres: spread over the bars' back.
const CLOTH_SETBACK: f64 = 0.03;

/// How much of the wind the cloth takes, 0–1: it is laced tight to the frame.
const CLOTH_WIND: f64 = 0.15;

/// The share of the leading side of a sail, which carries no cloth, that its bars
/// cover.
const LEADING_COVER: f64 = 0.3;

/// Builds the sails, turning about the origin in the plane facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(POST_BROWN, Surface::Wood);
  let cloth = Paint::new(LINEN, Surface::Cloth).blown(Wind::Even(CLOTH_WIND));
  // Fewer, farther-apart bars from far off: the same count rule as anything scattered.
  let bars = detail
    .count(whole((MILL_SAIL_LENGTH - FRAME_START) / BAR_SPACING))
    .max(2);
  let hub = Frame::IDENTITY
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::Z * (-HUB_LENGTH / 2.0));

  if !kit.is_horizon() {
    kit.add(
      &cylinder(HUB_RADIUS, HUB_LENGTH, kit.sides(HUB_SIDES)).placed(&hub),
      &Paint::new(DARK_TIMBER, Surface::Wood),
      Shading::Soft,
    );
  }

  for arm in 0..SAILS {
    let turned = Frame::IDENTITY.turned_about(Vec3::Z, FRAC_PI_2 * real(arm));
    // A box given by its low corner and size, in the arm's own frame: x out along the
    // stock, y across the sail.
    let mut bar = |low: Vec3, size: Vec3| {
      let shape = block(size.x, size.y, size.z)
        .moved(low + Vec3::new(size.x / 2.0, 0.0, 0.0))
        .placed(&turned);

      kit.add(&shape, &timber, Shading::Flat);
    };

    bar(
      Vec3::new(0.0, -STOCK_WIDTH / 2.0, 0.0),
      Vec3::new(MILL_SAIL_LENGTH, STOCK_WIDTH, STOCK_DEPTH),
    );

    if !detail.shows(BAR_SIDE * 2.0) && bars <= 2 {
      // From the horizon a sail is its stock and its cloth.
      let sheet = quad_sheet(
        // The leading board's side is open bars, which cover a third of it.
        Vec3::new(FRAME_START, -LEADING_WIDTH * LEADING_COVER, -CLOTH_SETBACK),
        Vec3::X * (MILL_SAIL_LENGTH - FRAME_START),
        Vec3::Y * (FRAME_WIDTH + LEADING_WIDTH * LEADING_COVER),
      );

      kit.sheet(&sheet.placed(&turned), &cloth);

      continue;
    }

    for at in 0..bars {
      let along =
        FRAME_START + (MILL_SAIL_LENGTH - FRAME_START - BAR_SIDE) * real(at) / real(bars - 1);

      bar(
        Vec3::new(along, -LEADING_WIDTH, 0.0),
        Vec3::new(BAR_SIDE, FRAME_WIDTH + LEADING_WIDTH, BAR_SIDE),
      );
    }

    for lath in 1..=LATHS {
      let across = FRAME_WIDTH * real(lath) / real(LATHS) - BAR_SIDE;

      bar(
        Vec3::new(FRAME_START, across, BAR_SIDE),
        Vec3::new(MILL_SAIL_LENGTH - FRAME_START, BAR_SIDE, BAR_SIDE),
      );
    }

    bar(
      Vec3::new(FRAME_START, -LEADING_WIDTH, BAR_SIDE),
      Vec3::new(MILL_SAIL_LENGTH - FRAME_START, BAR_SIDE, BAR_SIDE),
    );

    let sheet = quad_sheet(
      Vec3::new(FRAME_START, STOCK_WIDTH / 2.0, -CLOTH_SETBACK),
      Vec3::X * (MILL_SAIL_LENGTH - FRAME_START),
      Vec3::Y * (FRAME_WIDTH - STOCK_WIDTH / 2.0),
    );

    kit.sheet(&sheet.placed(&turned), &cloth);
  }

  kit.finish()
}
