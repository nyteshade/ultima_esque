//! A set of shelves: a boarded case with housed shelves, stocked with household goods.

use crate::math::Vec3;
use crate::mesh::Paint;
use crate::number::real;

use super::super::across::Across;
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, earthenware, mixed, pale_wood, pewter, plain, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{SHELVES_DEPTH, SHELVES_HEIGHT, SHELVES_WIDTH};
use super::super::wares::{
  BOWL_HEIGHT, CHEESE_HEIGHT, CHEESE_RADIUS, JUG_HEIGHT, LOAF, MUG_HEIGHT, PLATE_RADIUS, bowl,
  cheese, crust, jug, loaf, mug, plate_on_edge, rind,
};

/// Thickness of the two uprights and of the shelves, in metres: inch-and-a-quarter
/// boards, which carry a row of crocks over a five-foot span without sagging.
const BOARD: f64 = 0.032;

/// Thickness of the back's boards, in metres: half-inch matchboard.
const BACK: f64 = 0.013;

/// Width of one board of the back, in metres: six-inch boards.
const BACK_BOARD: f64 = 0.15;

/// How much darker the back boards are than the uprights: they are in the case's shadow.
const BACK_TONE: f64 = 0.8;

/// Height of the top of each shelf above the floor, in metres: the lowest clear of the
/// broom on a kick rail, then a foot and a half apart, the reach of a crock and a hand.
/// The last is the case's lid.
const SHELVES_AT: [f64; 5] = [0.13, 0.55, 0.98, 1.42, SHELVES_HEIGHT];

/// How far a shelf's front edge stands back from the uprights' front, in metres: a
/// housed shelf is stopped a little short so its joint does not show.
const STOPPED: f64 = 0.012;

/// Height of the rails across the case's front at its foot and under its lid, in
/// metres: a kick rail and a cornice rail, each two and a half inches.
const RAIL: f64 = 0.065;

/// Thickness of those rails, in metres.
const RAIL_THICK: f64 = 0.02;

/// Colours of the glazed crocks and the bolts of cloth. Same values as the wares in
/// `renderer/interiors/furniture/shelves.js`.
const WARES: [[u8; 3]; 6] = [
  [0x8a, 0x4a, 0x2e],
  [0x4a, 0x6a, 0x8a],
  [0xb8, 0x97, 0x3e],
  [0x6a, 0x7a, 0x4a],
  [0xa6, 0x3a, 0x2c],
  [0xd8, 0xcf, 0xbf],
];

/// Radius and height of a storage crock, in metres: a two-gallon salt-glazed jar.
const CROCK: (f64, f64) = (0.1, 0.24);

/// A crock's outline as (share of its radius, share of its height): foot, belly,
/// shoulder, a rolled rim, and a flat lid with its knob.
const CROCK_OUTLINE: [(f64, f64); 9] = [
  (0.72, 0.0),
  (1.0, 0.35),
  (0.95, 0.7),
  (0.7, 0.82),
  (0.78, 0.86),
  (0.74, 0.9),
  (0.2, 0.93),
  (0.22, 1.0),
  (0.0, 1.0),
];

/// Sides of a crock up close.
const CROCK_SIDES: usize = 18;

/// A folded bolt of cloth: its width, the thickness of one fold and its depth, in
/// metres. A yard-wide web folded to ten inches by eight.
const BOLT: [f64; 3] = [0.26, 0.05, 0.2];

/// How many bolts lie in a pile.
const BOLTS: usize = 3;

/// A deal box: its width, height and depth, in metres. A candle box, a foot long.
const BOX: [f64; 3] = [0.32, 0.17, 0.2];

/// Thickness of the box's lid, in metres, and how far it overhangs each way.
const LID: (f64, f64) = (0.015, 0.008);

/// How far each bowl of a stack stands above the one it nests in, in metres.
const NEST: f64 = 0.022;

/// How far back a plate leans against the back boards, in radians: a sixth of a right
/// angle, enough to stay put.
const PLATE_LEAN: f64 = 0.26;

/// How far from the back boards a leaning plate's rim stands on the shelf, in metres.
const PLATE_FOOT: f64 = 0.05;

/// How far south of the case's middle the goods stand, in metres: pushed to the back
/// of the shelf, clear of its edge.
const GOODS_Z: f64 = 0.01;

/// The depth of the one band that stands in for a shelf's goods from far off, in
/// metres: about what a crock or a bowl takes.
const BAND_DEPTH: f64 = 0.2;

/// The share of the box round each of a shelf's goods, seen from the front, that the
/// thing itself covers: a crock's swelling outline covers 0.83 of its box, a plate's
/// round 0.79, a loaf's dome three quarters, a box or a pile of cloth all of it.
/// Measured on the shelves' goods at the rung before the band, against the band.
const GOODS_FILL: f64 = 0.75;

/// One thing standing on a shelf.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Good {
  /// An earthenware jug.
  Jug,
  /// A lidded crock glazed the colour at this place in [`WARES`].
  Crock(usize),
  /// A stack of this many wooden bowls.
  Bowls(usize),
  /// A plate stood on edge: pewter if true, a wooden trencher if not.
  Plate(bool),
  /// A pewter mug.
  Mug,
  /// A loaf of bread.
  Loaf,
  /// A wheel of cheese.
  Cheese,
  /// A pile of folded cloth, the lowest of the colour at this place in [`WARES`].
  Cloth(usize),
  /// A deal box.
  Box,
}

/// What stands on each shelf, lowest first: each thing and where its middle is, in
/// metres east of the case's middle. Heavy things low, plates at eye height.
const STOCK: [&[(Good, f64)]; 4] = [
  &[
    (Good::Box, -0.48),
    (Good::Crock(0), -0.17),
    (Good::Crock(3), 0.07),
    (Good::Crock(1), 0.31),
    (Good::Jug, 0.56),
  ],
  &[
    (Good::Jug, -0.58),
    (Good::Bowls(4), -0.36),
    (Good::Cheese, -0.1),
    (Good::Loaf, 0.22),
    (Good::Mug, 0.46),
    (Good::Mug, 0.58),
  ],
  &[
    (Good::Plate(true), -0.55),
    (Good::Plate(false), -0.3),
    (Good::Plate(true), -0.05),
    (Good::Crock(4), 0.24),
    (Good::Bowls(2), 0.5),
  ],
  &[
    (Good::Cloth(1), -0.48),
    (Good::Cloth(4), -0.18),
    (Good::Cheese, 0.14),
    (Good::Mug, 0.36),
    (Good::Crock(2), 0.54),
  ],
];

impl Good {
  /// The width and the height it shows from the front, in metres.
  fn size(self) -> (f64, f64) {
    match self {
      Self::Jug => (CROCK.0 * 2.0, JUG_HEIGHT),
      Self::Crock(_) => (CROCK.0 * 2.0, CROCK.1),
      Self::Bowls(stacked) => (CROCK.0 * 2.0, BOWL_HEIGHT + NEST * real(stacked.max(1) - 1)),
      Self::Plate(_) => (PLATE_RADIUS * 2.0, PLATE_RADIUS * 2.0 * PLATE_LEAN.cos()),
      Self::Mug => (CROCK.0, MUG_HEIGHT),
      Self::Loaf => (LOAF.0 * 2.0, LOAF.2),
      Self::Cheese => (CHEESE_RADIUS * 2.0, CHEESE_HEIGHT),
      Self::Cloth(_) => (BOLT[0], BOLT[1] * real(BOLTS)),
      Self::Box => (BOX[0], BOX[1]),
    }
  }

  /// The one paint it shows as from too far to tell its parts.
  fn paint(self) -> Paint {
    match self {
      Self::Jug => earthenware(),
      Self::Crock(color) => glaze(color),
      Self::Bowls(_) | Self::Plate(false) | Self::Box => pale_wood(),
      Self::Plate(true) | Self::Mug => pewter(),
      Self::Loaf => crust(),
      Self::Cheese => rind(),
      Self::Cloth(color) => (1..BOLTS).fold(cloth(dyed(color)), |mean, fold| {
        mixed(&mean, &cloth(dyed(color + fold)), 1.0 / real(fold + 1))
      }),
    }
  }

  /// Builds it standing on a shelf at `on`, with the case's back boards `back` metres
  /// south of the case's middle (a negative number).
  fn build(self, kit: &mut Kit, on: Vec3, back: f64) {
    match self {
      Self::Jug => jug(kit, &earthenware(), on),
      Self::Crock(color) => {
        if kit.shows(CROCK.0) {
          kit.turned_to(&glaze(color), &CROCK_OUTLINE, CROCK, CROCK_SIDES, on);
        }
      }
      Self::Bowls(stacked) => {
        for nested in 0..stacked {
          bowl(kit, &pale_wood(), on + Vec3::Y * (NEST * real(nested)));
        }
      }
      Self::Plate(of_pewter) => {
        let paint = if of_pewter { pewter() } else { pale_wood() };
        let stood = back + PLATE_FOOT + PLATE_RADIUS * 2.0 * PLATE_LEAN.sin();

        plate_on_edge(kit, &paint, Vec3::new(on.x, on.y, stood), PLATE_LEAN);
      }
      Self::Mug => mug(kit, on),
      Self::Loaf => loaf(kit, on),
      Self::Cheese => cheese(kit, on),
      Self::Cloth(color) => {
        if kit.shows(BOLT[0] / 2.0) {
          for fold in 0..BOLTS {
            kit.worn(
              &cloth(dyed(color + fold)),
              BOLT,
              on + Vec3::Y * (BOLT[1] * real(fold)),
            );
          }
        }
      }
      Self::Box => {
        if kit.shows(BOX[0] / 2.0) {
          kit.worn(&pale_wood(), [BOX[0], BOX[1] - LID.0, BOX[2]], on);
          kit.worn(
            &pale_wood().toned(BACK_TONE),
            [BOX[0] + LID.1 * 2.0, LID.0, BOX[2] + LID.1 * 2.0],
            on + Vec3::Y * (BOX[1] - LID.0),
          );
        }
      }
    }
  }
}

/// The colour at a place in [`WARES`], counted round.
fn dyed(color: usize) -> [u8; 3] {
  WARES[color % WARES.len()]
}

/// The glaze of a crock of the colour at a place in [`WARES`].
fn glaze(color: usize) -> Paint {
  plain(dyed(color))
}

/// A set of shelves with its back to the north and its open side to the south: two
/// uprights, shelves housed into them, a matchboarded back, a kick rail and a cornice
/// rail, stocked with crocks, jugs, bowls, plates, bread, cheese, cloth and a box.
pub(in crate::furniture) fn shelves(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let inner = SHELVES_WIDTH - BOARD * 2.0;
  let back = -SHELVES_DEPTH / 2.0 + BACK;
  let front = SHELVES_DEPTH / 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [BOARD, SHELVES_HEIGHT - BOARD, SHELVES_DEPTH],
      Vec3::new(side * (SHELVES_WIDTH - BOARD) / 2.0, 0.0, 0.0),
    );
  }

  kit.planks(
    &dark_wood().toned(BACK_TONE),
    [inner, SHELVES_HEIGHT - BOARD, BACK],
    Vec3::new(0.0, 0.0, back - BACK / 2.0),
    Across::X,
    BACK_BOARD,
  );
  // The lid laps over the uprights; the rails close the front at foot and head.
  kit.worn(
    &dark_wood(),
    [SHELVES_WIDTH, BOARD, SHELVES_DEPTH],
    Vec3::Y * (SHELVES_HEIGHT - BOARD),
  );

  for y in [0.0, SHELVES_HEIGHT - BOARD - RAIL] {
    kit.worn(
      &dark_wood(),
      [inner, RAIL, RAIL_THICK],
      Vec3::new(0.0, y, front - RAIL_THICK / 2.0),
    );
  }

  for (row, &top) in SHELVES_AT.iter().enumerate() {
    let Some(stock) = STOCK.get(row) else {
      continue;
    };
    let depth = front - STOPPED - back;

    kit.worn(
      &wood(),
      [inner, BOARD, depth],
      Vec3::new(0.0, top - BOARD, back + depth / 2.0),
    );

    if kit.shows(CROCK.0) {
      for &(good, x) in *stock {
        good.build(kit, Vec3::new(x, top, GOODS_Z), back);
      }

      continue;
    }

    // Too far to tell the goods apart: the row of them as one band as wide as they
    // are together, as tall as they are on average, of the colour they mix to.
    let (mut width, mut area) = (0.0, 0.0);
    let mut mean = dark_wood();

    for &(good, _) in *stock {
      let size = good.size();

      width += size.0;
      area += size.0 * size.1;
      mean = mixed(&mean, &good.paint(), size.0 * size.1 / area);
    }

    // Between and round the goods the dark back shows: the band is painted with it by
    // the share of the band's front the goods leave open.
    let mean = mixed(&mean, &dark_wood().toned(BACK_TONE), 1.0 - GOODS_FILL);

    kit.block(
      &mean,
      [width.min(inner), area / width, BAND_DEPTH],
      Vec3::new(0.0, top, GOODS_Z),
    );
  }
}
