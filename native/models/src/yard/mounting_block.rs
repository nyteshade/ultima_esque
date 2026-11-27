//! A mounting block: three stone steps to climb into the saddle from.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{GREY_STONE, STONE_MOTTLE};

/// How many steps the block has.
const STEPS: usize = 3;

/// Rise of each step, in metres. Three of them bring a rider's foot to 0.75 m, level
/// with the stirrup of a 15-hand horse; old upping stocks stand 0.7 to 0.9 m.
const RISE: f64 = 0.25;

/// Going of each lower step, in metres: a boot's length.
const GOING: f64 = 0.3;

/// Going of the top step, in metres: room to stand and turn.
const TOP_GOING: f64 = 0.5;

/// Width of the block, in metres.
const WIDTH: f64 = 0.7;

/// How the stone is dressed: pick marks about 7 cm apart and up to 8 mm deep.
const PICKED: (f64, f64) = (0.07, 0.008);

/// Seed of the pick marks. Any fixed number serves.
const SEED: u32 = 7_103;

/// Builds the mounting block, its steps climbing from the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let depth = GOING * real(STEPS - 1) + TOP_GOING;
  let mut south = depth / 2.0;

  for step in 0..STEPS {
    let going = if step + 1 == STEPS { TOP_GOING } else { GOING };
    let height = RISE * real(step + 1);
    let middle = south - going / 2.0;

    kit.collide(Collider::rect(
      0.0,
      middle,
      WIDTH / 2.0,
      going / 2.0,
      height,
    ));
    kit.hewn_at(
      [WIDTH, height, going],
      Vec3::Z * middle,
      PICKED,
      &stone,
      SEED + u32::try_from(step).unwrap_or(0),
    );
    south -= going;
  }

  kit.finish()
}
