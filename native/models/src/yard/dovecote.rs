//! A pole dovecote: a boarded cote with flight holes under a pointed roof, on a tall
//! post.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cylinder, frustum};

use crate::landmark::kit::Kit;
use crate::landmark::palette::{BOARD_BROWN, POST_BROWN, SHINGLE};

/// Side and height of the post, in metres: the cote stands 3 m up, out of a cat's
/// spring.
const POST: (f64, f64) = (0.2, 3.0);

/// How many sides the cote has.
const SIDES: usize = 8;

/// How many sides the cote is drawn with on the horizon.
const HORIZON_SIDES: usize = 5;

/// Radius of the cote over its corners and its height, in metres: 4 ft across, with
/// two tiers of four nests.
const COTE: (f64, f64) = (0.62, 0.95);

/// Radius of the floor that the cote stands on, in metres: it juts out as an
/// alighting ledge.
const LEDGE: f64 = 0.8;

/// Radius of the roof at its eaves and its height, in metres.
const ROOF: (f64, f64) = (0.85, 0.75);

/// Radius of a flight hole, in metres: 4 in, a pigeon's width.
const HOLE: f64 = 0.055;

/// Colour seen in a flight hole: darkness.
const DARK: [u8; 3] = [0x1a, 0x14, 0x0c];

/// Length of the four braces under the floor, in metres.
const BRACE: f64 = 0.75;

/// Builds the dovecote.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let boards = Paint::new(BOARD_BROWN, Surface::Wood);
  let floor = POST.1;
  // On the horizon the cote is drawn with fewer sides than it has.
  let sides = if kit.is_horizon() {
    HORIZON_SIDES
  } else {
    SIDES
  };
  let eighth = Frame::IDENTITY.turned_y(TAU / 16.0);

  kit.collide(Collider::rect(0.0, 0.0, POST.0 / 2.0, POST.0 / 2.0, POST.1));
  kit.timber_at([POST.0, POST.1, POST.0], Vec3::ZERO, &post);
  kit.add(
    &cylinder(COTE.0, COTE.1, sides).placed(&eighth.moved(Vec3::Y * floor)),
    &boards,
    Shading::Flat,
  );
  kit.add(
    &frustum(ROOF.0, 0.0, ROOF.1, sides).placed(&eighth.moved(Vec3::Y * (floor + COTE.1))),
    &Paint::new(SHINGLE, Surface::Wood),
    Shading::Flat,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  kit.add(
    &cylinder(LEDGE, 0.05, SIDES).placed(&eighth.moved(Vec3::Y * (floor - 0.05))),
    &post,
    Shading::Flat,
  );

  for brace in 0..4 {
    let out = Vec3::X.turned_y(FRAC_PI_4 + TAU * real(brace) / 4.0);

    kit.beam(
      out * (POST.0 / 2.0) + Vec3::Y * (floor - BRACE * 0.8),
      out * (BRACE * 0.7) + Vec3::Y * (floor - 0.05),
      0.07,
      0.07,
      &post,
    );
  }

  if !kit.is_close() {
    return kit.finish();
  }

  // A flight hole in each face of each tier, and a perch under it.
  let face = COTE.0 * (TAU / 16.0).cos();

  for tier in 0..2 {
    for side in 0..SIDES {
      let out = Vec3::Z.turned_y(TAU * real(side) / real(SIDES));
      let at = out * face + Vec3::Y * (floor + COTE.1 * (0.28 + 0.45 * real(tier)));

      kit.rod(
        (at - out * 0.01, HOLE),
        (at + out * 0.006, HOLE),
        8,
        &Paint::new(DARK, Surface::Plain),
      );

      if tier == 1 && kit.is_near() {
        kit.rod(
          (at - Vec3::Y * (HOLE * 1.6), 0.01),
          (at - Vec3::Y * (HOLE * 1.6) + out * 0.12, 0.01),
          6,
          &post,
        );
      }
    }
  }

  kit.finish()
}
