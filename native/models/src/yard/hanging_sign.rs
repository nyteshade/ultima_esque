//! A painted sign hanging from an iron bracket fixed to a wall: an inn's or a shop's.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{prism, torus, tube};

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, IRON};

/// Height of the bracket's arm above the ground, in metres: the sign's foot is then
/// 2.2 m up, over the head of a man in a hat and under a first-floor jetty.
const ARM_AT: f64 = 3.2;

/// How far the arm stands out from the wall, in metres.
const ARM: f64 = 1.1;

/// Radius of the arm's iron bar, in metres: inch-and-a-quarter square bar, drawn round.
const BAR: f64 = 0.016;

/// How far below the arm the scrolled stay meets the wall, in metres.
const STAY: f64 = 0.55;

/// Width, height and thickness of the board, in metres: 2 ft 4 in by 3 ft.
const BOARD: (f64, f64, f64) = (0.7, 0.9, 0.035);

/// Width of the board's frame, in metres.
const FRAME: f64 = 0.05;

/// How far below the arm the board's top hangs, in metres: on two links.
const DROP: f64 = 0.1;

/// Half the width and half the height of the painted device, in metres: a lozenge.
const DEVICE: (f64, f64) = (0.2, 0.28);

/// How many pieces the scrolled stay is bent in up close.
const SCROLL: usize = 10;

/// Builds the sign: its bracket's back plate against a wall at z = 0, the arm standing
/// out to the south, the board `board` with a device `emblem` facing east and west.
pub(super) fn build(board: [u8; 3], emblem: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let iron = Paint::new(IRON, Surface::Metal);
  let (wide, tall, thick) = BOARD;
  let top = ARM_AT - DROP;
  let middle = Vec3::new(0.0, top - tall / 2.0, ARM - wide / 2.0 - 0.08);

  // Nothing of it is in a walker's way: it hangs overhead.
  kit.collide(Collider {
    base: top - tall,
    ..Collider::rect(0.0, middle.z, thick / 2.0, wide / 2.0, tall)
  });
  kit.rod(
    (Vec3::Y * ARM_AT, BAR),
    (Vec3::new(0.0, ARM_AT, ARM), BAR),
    ROUND_SIDES,
    &iron,
  );
  kit.boxed(
    [thick, tall, wide],
    middle - Vec3::Y * (tall / 2.0),
    &Paint::new(board, Surface::Wood),
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  // The stay: a quarter scroll from the wall below up to the arm.
  let pieces = kit.bands(SCROLL);
  let path: Vec<(Vec3, f64)> = (0..=pieces)
    .map(|piece| {
      let angle = FRAC_PI_2 * real(piece) / real(pieces);

      (
        Vec3::new(0.0, ARM_AT - STAY * angle.cos(), ARM * 0.75 * angle.sin()),
        BAR * 0.8,
      )
    })
    .collect();

  kit.add(
    &tube(&path, kit.sides(THIN_SIDES).max(5)),
    &iron,
    Shading::Soft,
  );
  kit.boxed(
    [0.08, STAY + 0.15, 0.012],
    Vec3::Y * (ARM_AT - STAY - 0.05),
    &iron,
  );

  if !kit.is_close() {
    return kit.finish();
  }

  let dark = Paint::new(DARK_TIMBER, Surface::Wood);

  for (across, up) in [
    (0.0, tall / 2.0 - FRAME / 2.0),
    (0.0, -tall / 2.0 + FRAME / 2.0),
  ] {
    kit.timber_at(
      [thick + 0.016, FRAME, wide + 0.01],
      middle + Vec3::new(across, up - FRAME / 2.0, 0.0),
      &dark,
    );
  }

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [thick + 0.016, tall, FRAME],
      middle + Vec3::new(0.0, -tall / 2.0, side * (wide / 2.0 - FRAME / 2.0)),
      &dark,
    );

    // A link from the arm to the board.
    let link = Frame::IDENTITY
      .turned_about(Vec3::Z, FRAC_PI_2)
      .moved(Vec3::new(
        0.0,
        ARM_AT - DROP / 2.0,
        middle.z + side * wide / 3.0,
      ));

    kit.place(torus(DROP / 2.0, 0.006, 8, 4), &link, &iron, Shading::Soft);
  }

  // The device: a lozenge standing a little proud of each face.
  let lozenge = [
    (-DEVICE.0, 0.0),
    (0.0, -DEVICE.1),
    (DEVICE.0, 0.0),
    (0.0, DEVICE.1),
  ];

  kit.add(
    &prism(
      &lozenge,
      middle - Vec3::X * (thick / 2.0 + 0.004),
      middle + Vec3::X * (thick / 2.0 + 0.004),
      Vec3::Y,
    ),
    &Paint::new(emblem, Surface::Plain),
    Shading::Flat,
  );
  kit.finish()
}
