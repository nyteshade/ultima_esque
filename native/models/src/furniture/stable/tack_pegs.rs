//! A saddle on its rack and a bridle on its peg, on a stable wall.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::real;
use crate::shape::tube;

use super::super::extent::Extent;
use super::super::form::{pad, rounded};
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, leather};

/// Width of the group along the wall, in metres: a saddle and a bridle beside it.
const WIDTH: f64 = 1.0;

/// How far the saddle rack stands out from the wall, in metres: a saddle's length.
const DEPTH: f64 = 0.6;

/// Height of the saddle rack's bar, in metres: 1.15, a lift from the hip.
const RACK_HEIGHT: f64 = 1.15;

/// Height of the bridle's peg, in metres.
const PEG_HEIGHT: f64 = 1.6;

/// The rack's bar: its width and height, in metres. A four-inch pole the saddle's
/// gullet sits over.
const BAR: (f64, f64) = (0.1, 0.08);

/// Side of the post that carries the outer end of the rack's bar, in metres.
const POST: f64 = 0.08;

/// The board on the wall the rack and the peg are fixed to: its height and thickness.
const BOARD: (f64, f64) = (0.14, 0.03);

/// The saddle: half its width over the flaps, its length and its seat's rise over
/// the bar, in metres. A medieval riding saddle with a high pommel and cantle.
const SADDLE: (f64, f64, f64) = (0.24, 0.52, 0.05);

/// How far the seat's leather rises to meet the pommel and the cantle, in metres.
const BOWS: (f64, f64) = (0.03, 0.04);

/// How far the flaps hang below the seat, in metres.
const FLAP: f64 = 0.34;

/// Thickness of the saddle's leather over its tree, in metres.
const HIDE: f64 = 0.03;

/// Squares the saddle is cut into across and along, up close.
const SQUARES: (usize, usize) = (14, 12);

/// Where the saddle and the bridle hang, in metres east of the middle.
const AT: (f64, f64) = (-0.2, 0.33);

/// The bridle's loop: half its width and its length, in metres.
const BRIDLE: (f64, f64) = (0.09, 0.55);

/// Half the thickness of the bridle's straps as they are drawn, in metres.
const STRAP: f64 = 0.007;

/// Sides of a strap up close.
const STRAP_SIDES: usize = 6;

/// How many straight lengths the bridle's loop is drawn in, up close.
const LOOP_STEPS: usize = 12;

/// The room a saddle rack and a bridle peg take.
pub(in crate::furniture) fn tack_pegs_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, PEG_HEIGHT + BOARD.0 / 2.0)
}

/// Tack on the wall to the north: a board carrying a saddle rack with a saddle on it,
/// its pommel to the wall, and a peg with a bridle hanging from it.
pub(in crate::furniture) fn tack_pegs(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &leather(),
      [SADDLE.0 * 2.0, FLAP, DEPTH],
      Vec3::new(AT.0, RACK_HEIGHT + SADDLE.2 - FLAP, 0.0),
    );
    kit.block(
      &dark_wood(),
      [POST, RACK_HEIGHT - BAR.1, POST],
      Vec3::new(AT.0, 0.0, DEPTH / 2.0 - HIDE - POST / 2.0),
    );

    return;
  }

  let wall = -DEPTH / 2.0;

  for height in [RACK_HEIGHT, PEG_HEIGHT] {
    kit.worn(
      &dark_wood(),
      [WIDTH, BOARD.0, BOARD.1],
      Vec3::new(0.0, height - BOARD.0 / 2.0, wall + BOARD.1 / 2.0),
    );
  }

  let reach = DEPTH - BOARD.1 - HIDE;

  kit.worn(
    &dark_wood(),
    [BAR.0, BAR.1, reach],
    Vec3::new(AT.0, RACK_HEIGHT - BAR.1, wall + BOARD.1 + reach / 2.0),
  );

  // A post under the bar's outer end: a loaded saddle is too heavy for a bracket.
  kit.worn(
    &dark_wood(),
    [POST, RACK_HEIGHT - BAR.1, POST],
    Vec3::new(AT.0, 0.0, DEPTH / 2.0 - HIDE - POST / 2.0),
  );

  // The saddle: one hide over the bar, humped along its middle, rising to the pommel
  // at the wall and the cantle at the front, its flaps hanging each side.
  let (columns, rows) = (
    kit.detail.bands(SQUARES.0).max(4),
    kit.detail.bands(SQUARES.1).max(2),
  );
  let from = wall + BOARD.1 + HIDE;
  let skin = |lift: f64| {
    move |u: f64, v: f64| {
      let across = u * 2.0 - 1.0;
      // Flat over the seat, then falling away to the flaps.
      let over = ((across.abs() - SEAT_SHARE) / (1.0 - SEAT_SHARE)).max(0.0);
      let fall = over * over * FLAP;
      let bows = BOWS.0 * (1.0 - v).powi(BOW_RISE) + BOWS.1 * v.powi(BOW_RISE);
      let narrow = 1.0 - BOW_PINCH * ((v * 2.0 - 1.0).powi(4));
      let y = RACK_HEIGHT + SADDLE.2 + bows * (1.0 - across.abs()) - fall + lift;

      Vec3::new(
        AT.0 + across * SADDLE.0 * (SEAT_SHARE + (1.0 - SEAT_SHARE) * narrow),
        y,
        from + SADDLE.1 * v,
      )
    }
  };

  kit.solid(
    pad(columns, rows, skin(HIDE), skin(0.0)),
    &leather(),
    Shading::Round,
  );

  // The tree's two bows: the pommel at the wall end, narrow and upright, and the
  // cantle at the front, broad and raked, each a plate of wood under leather.
  for (along, bow) in [(BOW_INSET, POMMEL), (SADDLE.1 - BOW_INSET, CANTLE)] {
    let foot = Vec3::new(AT.0, RACK_HEIGHT + SADDLE.2, from + along);
    let reach = Vec3::X * (bow.0 - bow.1 / 2.0);
    let middle = foot + Vec3::Y * (bow.1 / 2.0);

    kit.body(
      &leather().toned(BOW_TONE),
      &rounded(
        &[
          (middle - reach, HIDE, bow.1 / 2.0 * BOW_ENDS),
          (middle, HIDE, bow.1 / 2.0),
          (middle + reach, HIDE, bow.1 / 2.0 * BOW_ENDS),
        ],
        Vec3::Z,
        Vec3::Y,
        2,
      ),
      SQUARES.0,
    );
  }

  if !kit.shows(BRIDLE.0) {
    return;
  }

  // A stirrup each side: a leather hung from under the skirt, and the iron on it.
  for side in [-1.0, 1.0] {
    let top = Vec3::new(
      AT.0 + side * (SADDLE.0 + STRAP),
      RACK_HEIGHT + SADDLE.2 - FLAP * STIRRUP_FROM,
      from + SADDLE.1 * STIRRUP_AT,
    );
    let foot = top - Vec3::Y * STIRRUP.0;

    kit.bar(&leather(), top, foot, STRAP, STRAP_SIDES);

    for end in [-1.0, 1.0] {
      kit.bar(
        &iron(),
        foot,
        foot + Vec3::new(0.0, -STIRRUP.1, end * STIRRUP.1 / 2.0),
        STRAP / 2.0,
        STRAP_SIDES,
      );
    }

    kit.bar(
      &iron(),
      foot + Vec3::new(0.0, -STIRRUP.1, -STIRRUP.1 / 2.0),
      foot + Vec3::new(0.0, -STIRRUP.1, STIRRUP.1 / 2.0),
      STRAP,
      STRAP_SIDES,
    );
  }

  // The bridle: a long loop of strap from the peg, with the bit across its foot.
  let peg = Vec3::new(AT.1, PEG_HEIGHT, wall + BOARD.1);
  let hang = peg + Vec3::Z * PEG_OUT;

  kit.bar(
    &dark_wood(),
    peg,
    hang + Vec3::Z * STRAP,
    STRAP * 2.0,
    STRAP_SIDES,
  );

  let steps = kit.detail.bands(LOOP_STEPS).max(4);
  let path: Vec<(Vec3, f64)> = (0..=steps)
    .map(|step| {
      let angle = PI * (real(step) / real(steps) * 2.0 - 0.5);
      // A loop pulled long by its own weight: round at the foot, pinched at the peg.
      let (sin, cos) = angle.sin_cos();

      (
        hang + Vec3::new(BRIDLE.0 * cos, -BRIDLE.1 / 2.0 * (1.0 + sin), 0.0),
        STRAP,
      )
    })
    .collect();

  kit.solid(
    tube(&path, kit.fair_sides(STRAP_SIDES)),
    &leather(),
    Shading::Soft,
  );
  kit.bar(
    &iron(),
    hang + Vec3::new(-BRIDLE.0 * BIT_OVER, -BRIDLE.1 * BIT_AT, 0.0),
    hang + Vec3::new(BRIDLE.0 * BIT_OVER, -BRIDLE.1 * BIT_AT, 0.0),
    STRAP,
    STRAP_SIDES,
  );
}

/// How much narrower the saddle is at its pommel and its cantle than at its seat.
const BOW_PINCH: f64 = 0.35;

/// The share of the saddle's half-width that is its seat: it does not narrow at the
/// bows, and the flaps fall away outside it.
const SEAT_SHARE: f64 = 0.45;

/// How sharply the pommel and the cantle rise at the ends of the seat: the power of
/// the fall-off toward the seat's middle.
const BOW_RISE: i32 = 10;

/// How far the bridle's peg stands out from the board, in metres.
const PEG_OUT: f64 = 0.07;

/// How far the bit stands out each side of the loop, as a multiple of its half-width.
const BIT_OVER: f64 = 1.25;

/// How far down the bridle's loop the bit hangs, as a share of its length.
const BIT_AT: f64 = 0.8;

/// How far in from each end of the saddle its bows stand, in metres.
const BOW_INSET: f64 = 0.04;

/// The pommel: half its width and its height over the seat, in metres. A high narrow
/// fork, a hand's breadth across.
const POMMEL: (f64, f64) = (0.1, 0.13);

/// The cantle: half its width and its height over the seat, in metres. A broad raised
/// back that wraps the rider's hips.
const CANTLE: (f64, f64) = (0.17, 0.15);

/// How much lower a bow is at its two ends than in its middle.
const BOW_ENDS: f64 = 0.6;

/// How much darker the bows' leather is than the seat's: handled, and waxed.
const BOW_TONE: f64 = 0.8;

/// A stirrup: the length of its leather and the width of its iron, in metres.
const STIRRUP: (f64, f64) = (0.3, 0.11);

/// How far down the skirt a stirrup leather is hung from, as a share of the skirt.
const STIRRUP_FROM: f64 = 0.55;

/// Where along the saddle the stirrups hang, as a share of its length from the pommel.
const STIRRUP_AT: f64 = 0.4;
