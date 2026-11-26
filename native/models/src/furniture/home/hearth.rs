//! A stone fireplace with its chimney breast.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::prism;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, plain, stone, stone_of};
use super::super::piece::Piece;
use super::super::piece_extent::HEARTH_DEPTH;

/// Colour of the hearth's light. Same value as the hearth's light in
/// `renderer/interiors/furniture/hearth.js`.
const LIGHT: [u8; 3] = [0xff, 0x9a, 0x4a];

/// Strength of the hearth's light. Same value as in hearth.js.
const LIGHT_POWER: f64 = 13.0;

/// Colour of the sooted back of the firebox. Same value as the firebox in hearth.js.
const SOOT: [u8; 3] = [0x15, 0x12, 0x0f];

/// Colour of a split log's bark.
const LOG: [u8; 3] = [0x4a, 0x35, 0x26];

/// Thickness of the hearthstone on the floor, in metres.
const HEARTHSTONE: f64 = 0.06;

/// Width of each jamb, in metres: a pier of foot-wide blocks.
const JAMB_WIDTH: f64 = 0.3;

/// How far out from the wall the jambs and the lintel stand, in metres; the hearthstone
/// runs on in front of them to the full depth.
const JAMB_DEPTH: f64 = 0.62;

/// Height of the opening under the lintel, in metres: to stoop and tend a pot.
const OPENING_HEIGHT: f64 = 1.15;

/// How many courses of block each jamb is built in.
const COURSES: usize = 5;

/// The joint between blocks, in metres: a raked mortar joint.
const JOINT: f64 = 0.012;

/// Height of the lintel, in metres: one great stone.
const LINTEL_HEIGHT: f64 = 0.26;

/// Thickness of the mantel shelf over the lintel, in metres.
const MANTEL: f64 = 0.06;

/// How far the mantel overhangs the lintel in front, in metres.
const MANTEL_OVERHANG: f64 = 0.08;

/// Thickness of the firebox's back, in metres.
const FIREBACK: f64 = 0.12;

/// Width of the breast at its top, as a share of the hearth's width: it draws in to the
/// flue. Same proportion as the upper block in hearth.js (0.45).
const FLUE_SHARE: f64 = 0.45;

/// How far out from the wall the breast stands, in metres.
const BREAST_DEPTH: f64 = 0.5;

/// Radius of a log, in metres.
const LOG_RADIUS: f64 = 0.06;

/// Sides of a log up close.
const LOG_SIDES: usize = 7;

/// Height of the firedogs' bar above the hearthstone, in metres.
const DOG_HEIGHT: f64 = 0.12;

/// Thickness of the firedogs' iron, in metres.
const DOG_IRON: f64 = 0.015;

/// Radius of the cooking pot, in metres.
const POT_RADIUS: f64 = 0.14;

/// Height the pot hangs at, in metres: over the flames.
const POT_HEIGHT: f64 = 0.62;

/// Sides of the pot up close.
const POT_SIDES: usize = 12;

/// Radius of the flames' belly, in metres. Same value as the flame cone in hearth.js,
/// halved since there are three.
const FLAME_RADIUS: f64 = 0.11;

/// Height of the tallest flame, in metres.
const FLAME_HEIGHT: f64 = 0.42;

/// How far in front of the hearth its light is put, in metres, so the jambs do not
/// shadow the room from it.
const LIGHT_REACH: f64 = 0.35;

/// A fireplace `width` metres wide whose breast rises to `height`: hearthstone, two
/// jambs of coursed block, a lintel and mantel, a real recess with logs burning on
/// firedogs and a pot hung over them, and the breast drawing in to the flue.
pub(in crate::furniture) fn hearth(kit: &mut Kit, piece: &Piece, width: f64, height: f64) {
  let back = -HEARTH_DEPTH / 2.0;

  kit.light(
    LIGHT,
    LIGHT_POWER,
    Vec3::new(0.0, LIGHT_HEIGHT, HEARTH_DEPTH / 2.0 + LIGHT_REACH),
  );

  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  let stone = stone();
  let front = back + JAMB_DEPTH;
  let middle_z = back + JAMB_DEPTH / 2.0;
  let opening = (width - JAMB_WIDTH * 2.0).max(JAMB_WIDTH);
  let lintel_top = (HEARTHSTONE + OPENING_HEIGHT + LINTEL_HEIGHT).min(height - MANTEL);

  kit.worn(&stone, [width, HEARTHSTONE, HEARTH_DEPTH], Vec3::ZERO);

  let course = OPENING_HEIGHT / crate::number::real(COURSES);

  for side in [-1.0, 1.0] {
    let x = side * (width / 2.0 - JAMB_WIDTH / 2.0);

    if kit.shows(JOINT) {
      for at in 0..COURSES {
        let y = HEARTHSTONE + course * crate::number::real(at);

        kit.worn(
          &stone,
          [JAMB_WIDTH, course - JOINT, JAMB_DEPTH],
          Vec3::new(x, y, middle_z),
        );
      }
    } else {
      kit.block(
        &stone,
        [JAMB_WIDTH, OPENING_HEIGHT, JAMB_DEPTH],
        Vec3::new(x, HEARTHSTONE, middle_z),
      );
    }
  }

  kit.block(
    &plain(SOOT),
    [opening, OPENING_HEIGHT, FIREBACK],
    Vec3::new(0.0, HEARTHSTONE, back + FIREBACK / 2.0),
  );
  kit.worn(
    &stone,
    [width, lintel_top - HEARTHSTONE - OPENING_HEIGHT, JAMB_DEPTH],
    Vec3::new(0.0, HEARTHSTONE + OPENING_HEIGHT, middle_z),
  );
  kit.worn(
    &dark_wood(),
    [width, MANTEL, JAMB_DEPTH + MANTEL_OVERHANG],
    Vec3::new(0.0, lintel_top, middle_z + MANTEL_OVERHANG / 2.0),
  );

  // The breast: wide over the mantel, drawing in to the flue at the ceiling.
  let (low, high) = (lintel_top + MANTEL, height);
  let (wide, narrow) = (width / 2.0, width * FLUE_SHARE / 2.0);
  let outline = [
    (-wide, 0.0),
    (wide, 0.0),
    (narrow, high - low),
    (-narrow, high - low),
  ];
  let breast = prism(
    &outline,
    Vec3::new(0.0, low, back),
    Vec3::new(0.0, low, back + BREAST_DEPTH),
    Vec3::Y,
  );

  if high > low {
    kit.solid(breast, &stone_of(BREAST), Shading::Flat);
  }

  fire(kit, opening, front);
}

/// Colour of the plastered breast: the jambs' stone, a shade paler.
const BREAST: [u8; 3] = [0xa8, 0xa2, 0x97];

/// What is in the firebox: firedogs, logs across them, flames and a pot on a hook.
fn fire(kit: &mut Kit, opening: f64, front: f64) {
  let floor = HEARTHSTONE;
  let reach = (opening / 2.0 - LOG_RADIUS * 2.0).max(LOG_RADIUS);
  let fire_z = front - JAMB_DEPTH / 2.0 + FIREBACK / 2.0;

  if kit.shows(DOG_IRON) {
    for side in [-1.0, 1.0] {
      let x = side * reach * DOG_SPREAD;

      kit.block(
        &iron(),
        [DOG_IRON, DOG_IRON, DOG_LENGTH],
        Vec3::new(x, floor + DOG_HEIGHT, fire_z),
      );
      kit.block(
        &iron(),
        [DOG_IRON, DOG_HEIGHT * DOG_FRONT, DOG_IRON],
        Vec3::new(x, floor, fire_z + DOG_LENGTH / 2.0),
      );
      kit.block(
        &iron(),
        [DOG_IRON, DOG_HEIGHT, DOG_IRON],
        Vec3::new(x, floor, fire_z - DOG_LENGTH / 2.0 + DOG_IRON),
      );
    }
  }

  if kit.shows(LOG_RADIUS) {
    let lift = floor + DOG_HEIGHT + DOG_IRON + LOG_RADIUS;

    for (z, skew) in LOGS {
      kit.rod(
        &plain(LOG).on(crate::mesh::Surface::Bark),
        Vec3::new(-reach, lift, fire_z + z + skew),
        Vec3::new(reach, lift, fire_z + z - skew),
        (LOG_RADIUS, LOG_RADIUS * LOG_TAPER),
        LOG_SIDES,
      );
    }
  }

  let flames = floor + DOG_HEIGHT;

  kit.flame(Vec3::new(0.0, flames, fire_z), FLAME_RADIUS, FLAME_HEIGHT);

  if kit.shows(FLAME_RADIUS) {
    for (along, z, size) in LESSER_FLAMES {
      kit.flame(
        Vec3::new(reach * along, flames, fire_z + z),
        FLAME_RADIUS * size,
        FLAME_HEIGHT * size,
      );
    }
  }

  if kit.shows(POT_RADIUS) && opening > POT_RADIUS * POT_ROOM {
    let x = reach * POT_ASIDE;
    let pot_top = POT_RADIUS * POT_OUTLINE[POT_RIM].1;
    let hung = Vec3::new(x, floor + POT_HEIGHT, fire_z);

    kit.turned_to(
      &iron(),
      &POT_OUTLINE,
      (POT_RADIUS, POT_RADIUS),
      POT_SIDES,
      hung,
    );
    kit.block(
      &iron(),
      [DOG_IRON, OPENING_HEIGHT - POT_HEIGHT - pot_top, DOG_IRON],
      hung + Vec3::Y * pot_top,
    );
  }
}

/// How far apart the two firedogs stand, as a share of the logs' reach.
const DOG_SPREAD: f64 = 0.6;

/// Height of the hearth's light above the floor, in metres: the top of the flames.
const LIGHT_HEIGHT: f64 = 0.9;

/// Length of a firedog's bar, in metres.
const DOG_LENGTH: f64 = 0.36;

/// How much taller a firedog's front upright is than its bar is high: it stands up to
/// keep the logs from rolling out.
const DOG_FRONT: f64 = 2.5;

/// Where the two logs lie: metres south of the fire's middle, and how far each end is
/// skewed from lying square, in metres.
const LOGS: [(f64, f64); 2] = [(-0.09, 0.03), (0.07, -0.04)];

/// How much thinner a log is at one end than the other.
const LOG_TAPER: f64 = 0.9;

/// The two lesser flames beside the main one: where along the logs each stands (a share
/// of their reach), metres south of the fire's middle, and its size beside the main
/// flame's.
const LESSER_FLAMES: [(f64, f64, f64); 2] = [(-0.55, 0.04, 0.68), (0.5, -0.03, 0.8)];

/// How many of the pot's radii wide the opening must be for a pot to hang in it beside
/// the flames.
const POT_ROOM: f64 = 4.0;

/// How far to one side of the fire's middle the pot hangs, as a share of the logs'
/// reach.
const POT_ASIDE: f64 = 0.45;

/// The pot's outline as (share of its radius, height in radii): a round belly drawn in
/// to a neck and a lip, with the stew's surface inside.
const POT_OUTLINE: [(f64, f64); 6] = [
  (0.0, 0.0),
  (0.7, 0.07),
  (1.0, 0.7),
  (0.85, 1.3),
  (0.92, 1.4),
  (0.0, 1.25),
];

/// Which point of [`POT_OUTLINE`] is the neck its hanger is hooked to.
const POT_RIM: usize = 3;
