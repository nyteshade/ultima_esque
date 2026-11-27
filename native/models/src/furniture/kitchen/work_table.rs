//! A kitchen work table with what is being worked on it.

use crate::math::{Frame, Vec3};

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::form::rounded;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, earthenware, pale_wood, pewter, plain, wood};
use super::super::wares::{JUG_HEIGHT, bowl, jug};

/// Length of the table, in metres: five feet.
const WIDTH: f64 = 1.5;

/// Depth of the table, in metres.
const DEPTH: f64 = 0.7;

/// Height of the table's top, in metres: 0.86, to chop and knead at standing.
const TOP_HEIGHT: f64 = 0.86;

/// Thickness of the top, in metres: two and a half inches of beech, scrubbed pale.
const TOP: f64 = 0.065;

/// Width of one plank of the top, in metres.
const PLANK: f64 = 0.23;

/// Side of the four legs, in metres: four-inch stock.
const LEG: f64 = 0.09;

/// How far in from the top's edge the legs stand, in metres.
const LEG_INSET: f64 = 0.05;

/// Height of the shelf between the legs, in metres.
const SHELF: f64 = 0.18;

/// The rail under the top: its height and thickness, in metres.
const APRON: (f64, f64) = (0.11, 0.03);

/// The chopping block: its width, height and depth, in metres.
const BLOCK: [f64; 3] = [0.34, 0.06, 0.24];

/// The cleaver's blade: its length, thickness and depth, in metres.
const CLEAVER: [f64; 3] = [0.2, 0.005, 0.085];

/// Colour of the cleaver's steel. Same value as the spear heads in
/// `renderer/interiors/furniture/rack.js`.
const STEEL: [u8; 3] = [0xb9, 0xbc, 0xc2];

/// The loaf: half its length, half its width and half its height, in metres. A
/// two-pound cob.
const LOAF: (f64, f64, f64) = (0.12, 0.085, 0.05);

/// Colour of a baked crust. Same value as the loaf in
/// `renderer/interiors/furniture/tableware.js`.
const CRUST: [u8; 3] = [0xb8, 0x8a, 0x4a];

/// Sides of the loaf up close.
const LOAF_SIDES: usize = 12;

/// The room a work table takes.
pub(in crate::furniture) fn work_table_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, TOP_HEIGHT + JUG_HEIGHT)
}

/// A kitchen work table: a thick scrubbed top on four stout legs with a shelf, and on
/// it a chopping block with a cleaver, a loaf, a mixing bowl and a jug.
pub(in crate::furniture) fn work_table(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(&pale_wood(), [WIDTH, TOP_HEIGHT, DEPTH], Vec3::ZERO);

    return;
  }

  let under = TOP_HEIGHT - TOP;
  let (leg_x, leg_z) = (
    WIDTH / 2.0 - LEG_INSET - LEG / 2.0,
    DEPTH / 2.0 - LEG_INSET - LEG / 2.0,
  );

  kit.planks(
    &pale_wood(),
    [WIDTH, TOP, DEPTH],
    Vec3::Y * under,
    Across::Z,
    PLANK,
  );

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [LEG, under, LEG],
        Vec3::new(side * leg_x, 0.0, end * leg_z),
      );
    }

    kit.worn(
      &dark_wood(),
      [leg_x * 2.0, APRON.0, APRON.1],
      Vec3::new(0.0, under - APRON.0, side * leg_z),
    );
    kit.worn(
      &dark_wood(),
      [APRON.1, APRON.0, leg_z * 2.0],
      Vec3::new(side * leg_x, under - APRON.0, 0.0),
    );
  }

  kit.planks(
    &wood(),
    [leg_x * 2.0 + LEG, APRON.1, leg_z * 2.0 + LEG],
    Vec3::Y * SHELF,
    Across::Z,
    PLANK,
  );

  let on = |x: f64, z: f64| Vec3::new(WIDTH * x, TOP_HEIGHT, DEPTH * z);

  if kit.shows(BLOCK[1]) {
    let block = on(WARES[0].0, WARES[0].1);

    kit.worn(&wood(), BLOCK, block);
    kit.worn(
      &plain(STEEL).on(crate::mesh::Surface::Metal),
      CLEAVER,
      block + Vec3::new(BLOCK[0] / 8.0, BLOCK[1], 0.0),
    );
    kit.worn(
      &dark_wood(),
      [CLEAVER[0] / 2.0, CLEAVER[1] * 4.0, CLEAVER[2] / 3.0],
      block
        + Vec3::new(
          BLOCK[0] / 8.0 - CLEAVER[0] * HANDLE_BACK,
          BLOCK[1],
          CLEAVER[2] / 3.0,
        ),
    );
  }

  if kit.shows(LOAF.2 * 2.0) {
    let middle = on(WARES[1].0, WARES[1].1) + Vec3::Y * LOAF.2;
    let reach = Vec3::X * (LOAF.0 - LOAF.2);

    kit.body(
      &plain(CRUST),
      &rounded(
        &[
          (middle - reach, LOAF.1, LOAF.2),
          (middle + reach, LOAF.1, LOAF.2),
        ],
        Vec3::Z,
        Vec3::Y,
        LOAF_ENDS,
      ),
      LOAF_SIDES,
    );
  }

  kit.within(
    &Frame::IDENTITY
      .scaled(Vec3::new(MIXING_BOWL, MIXING_BOWL, MIXING_BOWL))
      .moved(on(WARES[2].0, WARES[2].1)),
    |kit| bowl(kit, &earthenware(), Vec3::ZERO),
  );
  jug(kit, &pewter(), on(WARES[3].0, WARES[3].1));
}

/// Where the chopping block, the loaf, the mixing bowl and the jug stand on the top,
/// each as shares of its width and its depth from its middle.
const WARES: [(f64, f64); 4] = [(-0.28, 0.1), (0.02, -0.2), (0.22, 0.12), (0.4, -0.22)];

/// How many times larger than an eating bowl the mixing bowl is.
const MIXING_BOWL: f64 = 1.7;

/// How many steps round each end of the loaf off.
const LOAF_ENDS: usize = 3;

/// How far back from the middle of the cleaver's blade the middle of its handle lies,
/// in blade lengths: the handle carries on from the blade's heel.
const HANDLE_BACK: f64 = 0.75;
