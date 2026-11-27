//! A timber pier, with what is waiting on it to be loaded.

use rules::harbour_site::PIER_LENGTH;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{quad_sheet, torus};

use super::cargo::{barrel, crate_box};
use super::kit::{Chance, Kit, THIN_SIDES};
use super::palette::{DARK_TIMBER, ROPE, TIMBER};

/// Width of the deck, in metres. Same value as in `renderer/models/harbour.js`: two
/// people pass, or one with a barrow.
const DECK_WIDTH: f64 = 2.3;

/// Height of the deck's top above the water, in metres: clear of an ordinary swell,
/// low enough to step down into a boat. harbour.js has 0.71.
const DECK_TOP: f64 = 0.65;

/// How far the deck runs back onto the shore, in metres. Same value as in harbour.js.
const ASHORE: f64 = 2.0;

/// Width of one deck plank along the pier, in metres: an 8-inch board.
const PLANK: f64 = 0.2;

/// Thickness of a deck plank, in metres: two inches.
const PLANK_THICKNESS: f64 = 0.05;

/// Gap between planks, in metres: to let the rain through.
const PLANK_GAP: f64 = 0.012;

/// Width and height of the two stringers the planks are nailed to, in metres.
const STRINGER: (f64, f64) = (0.15, 0.2);

/// How far each side of the middle the stringers and the piles stand, in metres. The
/// piles' figure is from harbour.js.
const PILE_ASIDE: f64 = 1.05;

/// Where the first pair of piles stands along the pier and how far apart the pairs
/// are, in metres. Same values as in harbour.js.
const PILE_SPACING: (f64, f64) = (1.0, 3.0);

/// Radius of a pile at its foot and its head, in metres. Same values as in harbour.js.
const PILE_RADII: (f64, f64) = (0.16, 0.14);

/// How far below the water a pile goes and how far above it its head stands, in
/// metres. Same values as in harbour.js (a 4 m pile centred 1.2 m down).
const PILE_SPAN: (f64, f64) = (-3.2, 0.8);

/// How many sides a pile has up close.
const PILE_SIDES: usize = 12;

/// Side of the cap beam that joins each pair of piles under the stringers, in metres.
const CAP_SIDE: f64 = 0.18;

/// Heights of the upper and lower ends of the cross-braces between a pair of piles, in
/// metres: from just under the cap down to below the low-water mark.
const BRACE_SPAN: (f64, f64) = (0.15, -1.5);

/// Width and thickness of a cross-brace, in metres: a 4-by-2.
const BRACE: (f64, f64) = (0.1, 0.05);

/// Mooring posts: x, z back from the pier's end, in metres. The first is the post in
/// harbour.js.
const MOORINGS: [(f64, f64); 2] = [(1.0, 4.0), (-1.0, 0.8)];

/// Radius and height above the deck of a mooring post, in metres. From harbour.js.
const MOORING: (f64, f64) = (0.1, 0.6);

/// How far a plank's ends are sawn short or long of the deck's edge, in metres.
const PLANK_RAGGED: f64 = 0.02;

/// How far one plank differs in brightness from the next, as a share: salt and sun
/// bleach each differently.
const PLANK_TONE: f64 = 0.14;

/// The ladder: how far back from the pier's head it hangs, the height of its foot
/// (below the water), how far it stands off the deck's edge, and half its width, in
/// metres.
const LADDER: (f64, f64, f64, f64) = (2.2, -1.2, 0.06, 0.2);

/// How far apart the ladder's rungs are, in metres: 10 in.
const RUNG_APART: f64 = 0.255;

/// Half the width of the two cards that stand for a pile on the horizon, in metres:
/// a pile's own half width (0.15) and a little over for what its brace and the cap
/// over it cover, seen from along the pier and from across it. (The cards were wider
/// while the stack of crates on the deck was left out of the horizon stand-in and
/// they covered for it too.)
const HORIZON_PILE: (f64, f64) = (0.18, 0.17);

/// Seed of the planks' weathering. Any fixed number serves.
const SEED: u32 = 3_301;

/// Where the barrel stands: x and z, in metres. Same values as in harbour.js.
const BARREL_AT: (f64, f64) = (-0.65, 3.2);

/// Radius of the barrel's heads and its height, in metres. Same values as in
/// harbour.js: a small cask.
const BARREL: (f64, f64) = (0.27, 0.8);

/// Colour of the barrel. Same value as in harbour.js.
const BARREL_COLOR: [u8; 3] = [0x7a, 0x5a, 0x36];

/// The two crates, one on the other: size (width, height, depth), x, z and turn. Same
/// values as in harbour.js.
const CRATES: [([f64; 3], f64, f64, f64); 2] = [
  ([0.7, 0.55, 0.7], 0.6, 6.4, 0.3),
  ([0.5, 0.4, 0.5], 0.5, 6.35, -0.2),
];

/// Colours of the crates. Same values as in harbour.js.
const CRATE_COLORS: [[u8; 3]; 2] = [[0x8a, 0x6a, 0x42], [0x96, 0x76, 0x4c]];

/// Where the coil of rope lies: x and z back from the pier's end, in metres. Same
/// values as in harbour.js.
const COIL_AT: (f64, f64) = (-0.6, 6.0);

/// The coil's two turns: radius and height above the deck, in metres. Radii from
/// harbour.js.
const COIL: [(f64, f64); 2] = [(0.22, 0.05), (0.17, 0.13)];

/// Thickness of the rope, as a radius in metres. Same value as in harbour.js.
const ROPE_RADIUS: f64 = 0.05;

/// How many segments a turn of rope is cut into up close.
const COIL_SEGMENTS: usize = 16;

/// Builds the pier, running out from the origin along +z.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let timber = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Bark);
  let length = PIER_LENGTH + ASHORE;
  let under = DECK_TOP - PLANK_THICKNESS;

  let pairs = whole((PIER_LENGTH - PILE_SPACING.0) / PILE_SPACING.1) + 1;
  let (low, high) = PILE_SPAN;

  if kit.detail().is_near() {
    // Every plank its own board: its own weathering, and its ends sawn a little long
    // or short of the line.
    let planks = whole(length / PLANK);
    let mut chance = Chance::new(SEED, 0);

    for plank in 0..planks {
      let base = Vec3::new(
        chance.about(PLANK_RAGGED),
        under,
        -ASHORE + (real(plank) + 0.5) * length / real(planks),
      );

      kit.timber_at(
        [
          DECK_WIDTH - 2.0 * PLANK_RAGGED,
          PLANK_THICKNESS,
          length / real(planks) - PLANK_GAP,
        ],
        base,
        &timber.toned(chance.tone(PLANK_TONE)),
      );
    }
  } else {
    // On the horizon the stringers under the deck are drawn as part of it.
    let deep = if kit.is_horizon() { STRINGER.1 } else { 0.0 };

    kit.boxed(
      [DECK_WIDTH, PLANK_THICKNESS + deep, length],
      Vec3::new(0.0, under - deep, PIER_LENGTH / 2.0 - ASHORE / 2.0),
      &timber,
    );
  }

  if kit.is_horizon() {
    // Each pile as two upright cards crossed, one seen from across the pier and one
    // from along it, so the pier still stands in the water from every side.
    for pair in 0..pairs {
      let z = PILE_SPACING.0 + real(pair) * PILE_SPACING.1;

      for side in [-1.0, 1.0] {
        let foot = Vec3::new(side * PILE_ASIDE, low, z);
        let tall = Vec3::Y * (under - low);

        for half in [Vec3::X * HORIZON_PILE.0, Vec3::Z * HORIZON_PILE.1] {
          kit.sheet(&quad_sheet(foot - half, half * 2.0, tall), &dark);
        }
      }
    }

    // The stacked crates as two crossed cards, as tall as the stack: the cargo is
    // the pale wood that stands up off the deck.
    let ([width, _, depth], x, z, _) = CRATES[0];
    let stack: f64 = CRATES.iter().map(|(size, ..)| size[1]).sum();
    let foot = Vec3::new(x, DECK_TOP, z);

    for half in [Vec3::X * (width / 2.0), Vec3::Z * (depth / 2.0)] {
      kit.sheet(
        &quad_sheet(foot - half, half * 2.0, Vec3::Y * stack),
        &Paint::new(CRATE_COLORS[0], Surface::Wood),
      );
    }

    return kit.finish();
  }

  for side in [-1.0, 1.0] {
    let x = side * (PILE_ASIDE - PILE_RADII.0 - STRINGER.0 / 2.0);
    let y = under - STRINGER.1 / 2.0;

    kit.beam(
      Vec3::new(x, y, -ASHORE),
      Vec3::new(x, y, PIER_LENGTH),
      STRINGER.0,
      STRINGER.1,
      &dark,
    );
  }

  for pair in 0..pairs {
    let z = PILE_SPACING.0 + real(pair) * PILE_SPACING.1;

    for side in [-1.0, 1.0] {
      kit.drum(
        PILE_RADII,
        high - low,
        Vec3::new(side * PILE_ASIDE, low, z),
        PILE_SIDES,
        &dark,
      );

      {
        kit.beam(
          Vec3::new(side * PILE_ASIDE, BRACE_SPAN.0, z + side * BRACE.1),
          Vec3::new(-side * PILE_ASIDE, BRACE_SPAN.1, z + side * BRACE.1),
          BRACE.1,
          BRACE.0,
          &dark,
        );
      }
    }

    let cap = under - STRINGER.1 - CAP_SIDE / 2.0;

    kit.beam(
      Vec3::new(-PILE_ASIDE, cap, z),
      Vec3::new(PILE_ASIDE, cap, z),
      CAP_SIDE,
      CAP_SIDE,
      &dark,
    );
  }

  for (x, back) in MOORINGS {
    let foot = Vec3::new(x, DECK_TOP, PIER_LENGTH - back);

    kit.drum((MOORING.0, MOORING.0), MOORING.1, foot, PILE_SIDES, &dark);
    kit.collide(Collider::round(
      foot.x,
      foot.z,
      MOORING.0,
      DECK_TOP + MOORING.1,
    ));
  }

  let cask = Vec3::new(BARREL_AT.0, DECK_TOP, BARREL_AT.1);

  barrel(
    &mut kit,
    cask,
    BARREL.0,
    BARREL.1,
    &Paint::new(BARREL_COLOR, Surface::Wood),
  );
  kit.collide(Collider::round(
    cask.x,
    cask.z,
    BARREL.0,
    DECK_TOP + BARREL.1,
  ));

  let mut stacked = DECK_TOP;

  for ((size, x, z, turn), color) in CRATES.into_iter().zip(CRATE_COLORS) {
    crate_box(
      &mut kit,
      size,
      Vec3::new(x, stacked, z),
      turn,
      &Paint::new(color, Surface::Wood),
    );
    stacked += size[1];
  }

  let ([width, _, depth], x, z, _) = CRATES[0];

  kit.collide(Collider::rect(x, z, width / 2.0, depth / 2.0, stacked));

  if kit.shows(ROPE_RADIUS * 2.0) {
    for (radius, lift) in COIL {
      let turn = torus(
        radius,
        ROPE_RADIUS,
        kit.sides(COIL_SEGMENTS),
        kit.sides(THIN_SIDES),
      )
      .placed(&Frame::at(Vec3::new(
        COIL_AT.0,
        DECK_TOP + lift,
        PIER_LENGTH - COIL_AT.1,
      )));

      kit.add(&turn, &Paint::new(ROPE, Surface::Cloth), Shading::Soft);
    }
  }

  // The ladder down to a boat, on the east side near the head.
  let (x, z) = (DECK_WIDTH / 2.0 + LADDER.2, PIER_LENGTH - LADDER.0);

  for side in [-1.0, 1.0] {
    kit.beam(
      Vec3::new(x, LADDER.1, z + side * LADDER.3),
      Vec3::new(x, DECK_TOP + 0.5, z + side * LADDER.3),
      0.05,
      0.07,
      &dark,
    );
  }

  if kit.is_close() {
    let rungs = whole((DECK_TOP - LADDER.1) / RUNG_APART);

    for rung in 0..rungs {
      let y = DECK_TOP - 0.1 - real(rung) * RUNG_APART;

      kit.rod(
        (Vec3::new(x, y, z - LADDER.3), 0.018),
        (Vec3::new(x, y, z + LADDER.3), 0.018),
        THIN_SIDES,
        &timber,
      );
    }
  }

  kit.finish()
}
