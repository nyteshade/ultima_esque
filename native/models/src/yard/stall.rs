//! A market stall under a striped awning.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, MarkerKind, Model};
use crate::number::real;
use crate::shape::quad_sheet;

use crate::landmark::cargo::{barrel, crate_box};
use crate::landmark::kit::Kit;
use crate::landmark::palette::{DARK_TIMBER, LINEN, TIMBER};

/// Width, height and depth of the counter, in metres. Width and depth from
/// `renderer/interiors/yard/stall.js`; its 0.9 m top stays, a height to serve across.
const COUNTER: [f64; 3] = [2.8, 0.9, 1.2];

/// Thickness of the counter's top, in metres.
const TOP: f64 = 0.05;

/// How far the top overhangs the counter's sides, in metres.
const OVERHANG: f64 = 0.06;

/// How far each side of the middle the posts stand, along x and along z, in metres.
/// Same values as in stall.js.
const POSTS: (f64, f64) = (1.3, 0.8);

/// Side of a post, in metres. Same value as in stall.js.
const POST: f64 = 0.1;

/// How far short of the awning a post's top stops, in metres, so it never shows
/// through the cloth.
const POST_SHY: f64 = 0.02;

/// Height of the awning at its back (north) and front edges, in metres: stall.js tilts
/// a 2.1 m awning by 0.16 rad about its middle at 2.35 m, which is these two.
const AWNING: (f64, f64) = (2.52, 2.18);

/// Half the awning's width and half its depth, in metres. Same values as in stall.js.
const AWNING_HALF: (f64, f64) = (1.55, 1.05);

/// How many stripes the awning has.
const STRIPES: usize = 8;

/// How far the valance hangs from the awning's front edge, in metres.
const VALANCE: f64 = 0.22;

/// How much of the wind the awning takes, 0–1: it is laced to its frame, and bellies.
const AWNING_WIND: f64 = 0.35;

/// Where the four trays of wares sit along the counter, in metres. Same values as in
/// stall.js.
const TRAYS: [f64; 4] = [-0.95, -0.32, 0.32, 0.95];

/// Width, height and depth of a tray, in metres. Same values as in stall.js.
const TRAY: [f64; 3] = [0.5, 0.06, 0.7];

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

/// How far a fruit is out of round, as a share.
const FRUIT_LUMPINESS: f64 = 0.1;

/// How many fruits lie along a tray's width and depth.
const FRUIT_GRID: (usize, usize) = (4, 6);

/// Size of a stack of flat wares, in metres. Same value as in stall.js.
const STACK: [f64; 3] = [0.4, 0.22, 0.55];

/// Colour of a tray. Same value as in stall.js.
const TRAY_COLOR: [u8; 3] = [0xa8, 0x93, 0x5e];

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

/// Builds a stall with an awning striped in `awning` and linen.
pub(super) fn build(awning: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let wood = Paint::new(COUNTER_COLOR, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let [width, height, depth] = COUNTER;
  let (back, front) = AWNING;
  let (half_width, half_depth) = AWNING_HALF;

  kit.collide(Collider::rect(0.0, 0.0, BLOCKED.0, BLOCKED.1, back));
  kit.mark(MarkerKind::Post, Vec3::new(TRADER.0, 0.0, TRADER.1));
  kit.boxed([width, height - TOP, depth], Vec3::ZERO, &wood);

  let stripes = if kit.is_close() { STRIPES } else { 1 };

  for stripe in 0..stripes {
    let cloth = Paint::new(if stripe % 2 == 0 { awning } else { LINEN }, Surface::Cloth)
      .blown(Wind::Even(AWNING_WIND));
    let across = Vec3::X * (half_width * 2.0 / real(stripes));
    let corner = Vec3::new(-half_width, back, -half_depth) + across * real(stripe);
    let slope = Vec3::new(0.0, front - back, half_depth * 2.0);

    // Wound so the cloth's lit side looks up.
    kit.sheet(&quad_sheet(corner, slope, across), &cloth);

    if kit.is_close() {
      kit.sheet(
        &quad_sheet(corner + slope, Vec3::Y * -VALANCE, across),
        &cloth,
      );
    }
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  kit.boxed(
    [width + OVERHANG * 2.0, TOP, depth + OVERHANG * 2.0],
    Vec3::Y * (height - TOP),
    &Paint::new(TIMBER, Surface::Wood),
  );

  for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
    // Each post reaches the awning where it stands under the slope.
    let share = (z * POSTS.1 + half_depth) / (half_depth * 2.0);

    kit.boxed(
      [POST, back + (front - back) * share - POST_SHY, POST],
      Vec3::new(x * POSTS.0, 0.0, z * POSTS.1),
      &dark,
    );
  }

  let (size, x, z) = CRATE;
  let (head, tall, cask_x, cask_z) = BARREL;

  crate_box(&mut kit, size, Vec3::new(x, 0.0, z), 0.0, &dark);
  barrel(
    &mut kit,
    Vec3::new(cask_x, 0.0, cask_z),
    head,
    tall,
    &Paint::new(BARREL_COLOR, Surface::Wood),
  );
  kit.collide(Collider::rect(x, z, size[0] / 2.0, size[2] / 2.0, size[1]));
  kit.collide(Collider::round(cask_x, cask_z, head, tall));

  if !kit.is_close() {
    return kit.finish();
  }

  for (slot, along) in TRAYS.into_iter().enumerate() {
    let (color, round) = GOODS[slot * 2 % GOODS.len()];
    let tray = Vec3::new(along, height, 0.0);
    let ware = Paint::new(color, Surface::Plain);

    kit.boxed(TRAY, tray, &Paint::new(TRAY_COLOR, Surface::Wood));

    if !round || !kit.detail().is_near() {
      kit.boxed(STACK, tray + Vec3::Y * TRAY[1], &ware);

      continue;
    }

    for row in 0..FRUIT_GRID.1 {
      for column in 0..FRUIT_GRID.0 {
        let spot = Vec3::new(
          (real(column) + 0.5) / real(FRUIT_GRID.0) - 0.5,
          0.0,
          (real(row) + 0.5) / real(FRUIT_GRID.1) - 0.5,
        );
        let at = tray + Vec3::new(spot.x * TRAY[0], TRAY[1] + FRUIT, spot.z * TRAY[2]);
        let seed = u32::try_from((slot * FRUIT_GRID.1 + row) * FRUIT_GRID.0 + column).unwrap_or(0);

        kit.rock(FRUIT, 1, FRUIT_LUMPINESS, seed, &Frame::at(at), &ware);
      }
    }
  }

  kit.finish()
}
