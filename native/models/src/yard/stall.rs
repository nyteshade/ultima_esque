//! A market stall: a board on trestles heaped with wares, under a sagging striped
//! awning on four poles.

use std::f64::consts::PI;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, MarkerKind, Model};
use crate::number::real;

use crate::landmark::cargo::{barrel, crate_box};
use crate::landmark::kit::{Boards, Chance, Kit, ROUND_SIDES};
use crate::landmark::palette::{DARK_TIMBER, LINEN, POLE_BROWN};

/// Width, height and depth of the counter, in metres. Same values as in
/// `renderer/interiors/yard/stall.js`: a 9 ft board at hip height.
const COUNTER: [f64; 3] = [2.8, 0.9, 1.2];

/// Thickness of the counter's boards, in metres.
const TOP: f64 = 0.04;

/// How far in from each end of the board a trestle stands, in metres, and the width
/// and thickness of a trestle's legs.
const TRESTLE: (f64, f64, f64) = (0.45, 0.07, 0.045);

/// How far each side of the middle the poles stand, along x and along z, in metres.
/// Same values as in stall.js.
const POLES: (f64, f64) = (1.3, 0.8);

/// Radius of a pole, in metres: a 2.5 in ash pole.
const POLE: f64 = 0.032;

/// Height of the awning at its back (north) and front edges, in metres: stall.js tilts
/// a 2.1 m awning by 0.16 rad about its middle at 2.35 m, which is these two.
const AWNING: (f64, f64) = (2.52, 2.18);

/// Half the awning's width and half its depth, in metres. Same values as in stall.js.
const AWNING_HALF: (f64, f64) = (1.55, 1.05);

/// How far the cloth sags between its poles, in metres: a hand's breadth, as canvas
/// laced at its corners does.
const SAG: f64 = 0.11;

/// How many stripes the awning has.
const STRIPES: usize = 8;

/// How far the valance hangs from the awning's front edge at the middle of a
/// scallop and at the scallop's ends, in metres.
const VALANCE: (f64, f64) = (0.24, 0.1);

/// How the awning's cloth is cut up close: along each stripe's width and down the
/// awning's depth.
const CLOTH_CUTS: (usize, usize) = (3, 10);

/// How much of the wind the awning takes, 0–1: it is laced to its frame, and bellies.
const AWNING_WIND: f64 = 0.35;

/// Where the four baskets of wares sit along the counter, in metres. Same values as
/// the trays in stall.js.
const BASKETS: [f64; 4] = [-0.95, -0.32, 0.32, 0.95];

/// Width, height and depth of a basket, in metres. The plan is that of stall.js's
/// trays; the sides are a hand high.
const BASKET: [f64; 3] = [0.5, 0.1, 0.7];

/// The wares: colour, and whether they are round (fruit) or flat (loaves, cloth). Same
/// values as `GOODS` in stall.js.
const GOODS: [([u8; 3], bool); 7] = [
  ([0xd9, 0xa4, 0x41], true),
  ([0x7f, 0xae, 0x4c], true),
  ([0xb5, 0x48, 0x3a], true),
  ([0xe6, 0xdf, 0xcf], false),
  ([0x8a, 0x5a, 0x34], false),
  ([0xc9, 0x85, 0x3a], true),
  ([0x5a, 0x4a, 0x7a], false),
];

/// Radius of one fruit, in metres: an apple.
const FRUIT: f64 = 0.045;

/// How many fruits are heaped in a basket up close.
const FRUITS: usize = 34;

/// Size of one flat ware (a loaf, a folded cloth), in metres, and how many are
/// stacked in a basket.
const FLAT: ([f64; 3], usize) = ([0.38, 0.065, 0.24], 5);

/// Colour of a basket. Same value as the trays in stall.js.
const BASKET_COLOR: [u8; 3] = [0xa8, 0x93, 0x5e];

/// Colour of the counter. Same value as in stall.js.
const COUNTER_COLOR: [u8; 3] = [0x8a, 0x6a, 0x42];

/// The crate beside the stall: size, x and z, in metres. Same values as in stall.js.
const CRATE: ([f64; 3], f64, f64) = ([0.55, 0.5, 0.55], -1.9, 0.5);

/// The barrel beside the stall: head radius, height, x and z, in metres. Same values as
/// in stall.js.
const BARREL: (f64, f64, f64, f64) = (0.26, 0.75, 1.95, 0.3);

/// Colour of the barrel. Same value as in stall.js.
const BARREL_COLOR: [u8; 3] = [0x6b, 0x4a, 0x2e];

/// Where the trader stands: x and z, in metres. Same values as the trader in
/// `renderer/interiors/rooms/town.js`, behind the counter on its north side.
const TRADER: (f64, f64) = (0.3, -1.25);

/// Half the width and depth the stall blocks a walker with, in metres. Same values as
/// the collider in stall.js.
const BLOCKED: (f64, f64) = (1.5, 0.9);

/// Seed of the wares. Any fixed number serves.
const SEED: u32 = 5_201;

/// Height of the awning's cloth at a place: `across` and `back` each run from -1 to 1
/// over its width and from its front to its back.
fn cloth_height(across: f64, back: f64) -> f64 {
  let level = (AWNING.0 + AWNING.1) / 2.0 + (AWNING.0 - AWNING.1) / 2.0 * back;
  // It hangs lowest midway between the poles, which hold it at the corners.
  let slack = (PI / 2.0 * across).cos() * (0.4 + 0.6 * (PI / 2.0 * back).cos());

  level - SAG * slack
}

/// Builds a stall with an awning striped in `awning` and linen.
pub(super) fn build(awning: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let wood = Paint::new(COUNTER_COLOR, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let [width, height, depth] = COUNTER;

  kit.collide(Collider::rect(0.0, 0.0, BLOCKED.0, BLOCKED.1, AWNING.0));
  kit.mark(MarkerKind::Post, Vec3::new(TRADER.0, 0.0, TRADER.1));

  // The counter: boards on two trestles.
  if !kit.is_horizon() {
    kit.boards(
      &Boards {
        width: depth,
        length: width,
        thickness: TOP,
        board: 0.3,
        gap: 0.008,
      },
      &Frame::IDENTITY
        .turned_y(std::f64::consts::FRAC_PI_2)
        .moved(Vec3::Y * (height - TOP)),
      &wood,
      SEED,
    );
  }

  for side in [-1.0, 1.0] {
    let x = side * (width / 2.0 - TRESTLE.0);

    if kit.is_horizon() {
      break;
    }

    for lean in [-1.0, 1.0] {
      kit.beam(
        Vec3::new(x, 0.0, lean * depth * 0.45),
        Vec3::new(x, height - TOP, lean * depth * 0.12),
        TRESTLE.2,
        TRESTLE.1,
        &dark,
      );
    }

    kit.timber_at(
      [TRESTLE.2, TRESTLE.1, depth * 0.5],
      Vec3::new(x, height * 0.4, 0.0),
      &dark,
    );
  }

  // The four poles and the awning laced to their heads.
  let pole = Paint::new(POLE_BROWN, Surface::Wood);

  for (east, south) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
    let foot = Vec3::new(east * POLES.0, 0.0, south * POLES.1);
    let head = Vec3::new(
      east * (AWNING_HALF.0 - 0.06),
      cloth_height(east, -south) - 0.01,
      south * (AWNING_HALF.1 - 0.06),
    );

    if kit.is_horizon() {
      // On the horizon the stall is its counter, its two front poles and its awning.
      if south > 0.0 {
        kit.beam(foot, head, POLE * 2.0, POLE * 2.0, &pole);
      }

      continue;
    }

    kit.rod((foot, POLE), (head, POLE * 0.8), ROUND_SIDES, &pole);
  }

  let stripes = if kit.is_close() { STRIPES } else { 1 };
  let dyed = Paint::new(awning, Surface::Cloth).blown(Wind::Even(AWNING_WIND));
  let plain = Paint::new(LINEN, Surface::Cloth).blown(Wind::Even(AWNING_WIND));

  // From far off the stripes run together into the colour between them.
  let blend = Paint {
    color: [0, 1, 2].map(|channel| (dyed.color[channel] + plain.color[channel]) / 2.0),
    ..dyed
  };

  for stripe in 0..stripes {
    let paint = if stripes == 1 {
      &blend
    } else if stripe % 2 == 0 {
      &dyed
    } else {
      &plain
    };
    let edge = |share: f64| (real(stripe) + share) / real(stripes) * 2.0 - 1.0;

    kit.cloth(
      // One sheet from far off is still cut across, to keep its sag.
      if stripes == 1 {
        (STRIPES, CLOTH_CUTS.1)
      } else {
        CLOTH_CUTS
      },
      |across, down| {
        let (x, back) = (edge(across), 1.0 - 2.0 * down);

        Vec3::new(
          x * AWNING_HALF.0,
          cloth_height(x, back),
          -back * AWNING_HALF.1,
        )
      },
      paint,
    );
    // The valance: a scallop hanging from the front edge under each stripe.
    kit.cloth(
      (CLOTH_CUTS.0 * 2, 1),
      |across, down| {
        let x = edge(across);
        let scallop = if stripes == 1 {
          0.6
        } else {
          (PI * across).sin()
        };
        let drop = VALANCE.1 + (VALANCE.0 - VALANCE.1) * scallop;

        Vec3::new(
          x * AWNING_HALF.0,
          cloth_height(x, -1.0) - drop * down,
          AWNING_HALF.1 + 0.01 * down,
        )
      },
      paint,
    );
  }

  if kit.is_horizon() {
    // The wares as a thickening of the board, and the crate and the cask as blocks.
    kit.boxed(
      [width, TOP + BASKET[1] * 2.2, depth],
      Vec3::Y * (height - TOP),
      &wood,
    );
    kit.boxed(CRATE.0, Vec3::new(CRATE.1, 0.0, CRATE.2), &wood);
    kit.boxed(
      [BARREL.0 * 2.0, BARREL.1, BARREL.0 * 2.0],
      Vec3::new(BARREL.2, 0.0, BARREL.3),
      &Paint::new(BARREL_COLOR, Surface::Wood),
    );

    return kit.finish();
  }

  // What stands beside the stall.
  let (size, x, z) = CRATE;
  let (head, tall, cask_x, cask_z) = BARREL;

  kit.collide(Collider::rect(x, z, size[0] / 2.0, size[2] / 2.0, size[1]));
  kit.collide(Collider::round(cask_x, cask_z, head, tall));
  crate_box(&mut kit, size, Vec3::new(x, 0.0, z), 0.2, &wood);
  barrel(
    &mut kit,
    Vec3::new(cask_x, 0.0, cask_z),
    head,
    tall,
    &Paint::new(BARREL_COLOR, Surface::Wood),
  );

  // The wares, a basket of each.
  let mut chance = Chance::new(SEED, 0);
  let basket = Paint::new(BASKET_COLOR, Surface::Thatch);

  for (number, east) in BASKETS.into_iter().enumerate() {
    let (color, round) = GOODS[(number * 3 + 1) % GOODS.len()];
    let ware = Paint::new(
      color,
      if round {
        Surface::Plain
      } else {
        Surface::Cloth
      },
    );
    let base = Vec3::new(east, height, 0.0);

    if !kit.is_close() {
      // From far off a basket and its wares are one heap.
      kit.boxed([BASKET[0], BASKET[1] * 2.2, BASKET[2]], base, &ware);

      continue;
    }

    kit.boxed(BASKET, base, &basket);

    if round && !kit.is_near() {
      // Across a street a heap of fruit is one mound.
      let heap = Frame::IDENTITY
        .scaled(Vec3::new(BASKET[0] * 0.42, FRUIT * 2.6, BASKET[2] * 0.42))
        .moved(base + Vec3::Y * BASKET[1]);

      kit.rock(1.0, 2, 0.15, SEED, &heap, &ware);
    } else if round {
      for fruit in 0..kit.detail().count(FRUITS).min(FRUITS * 2) {
        // Heaped: the later ones lie higher and nearer the middle.
        let up = real(fruit) / real(FRUITS);
        let spread = 1.0 - 0.6 * up;
        let at = base
          + Vec3::new(
            chance.about(BASKET[0] / 2.0 - FRUIT) * spread,
            BASKET[1] + FRUIT * (0.4 + 2.2 * up),
            chance.about(BASKET[2] / 2.0 - FRUIT) * spread,
          );

        kit.rock(
          FRUIT,
          1,
          0.1,
          chance.seed(),
          &Frame::at(at),
          &ware.toned(chance.tone(0.15)),
        );
      }
    } else {
      for layer in 0..FLAT.1 {
        kit.timber(
          FLAT.0,
          &Frame::IDENTITY.turned_y(chance.about(0.25)).moved(
            base
              + Vec3::new(
                chance.about(0.03),
                BASKET[1] + FLAT.0[1] * real(layer),
                chance.about(0.15),
              ),
          ),
          &ware.toned(chance.tone(0.12)),
        );
      }
    }
  }

  kit.finish()
}
