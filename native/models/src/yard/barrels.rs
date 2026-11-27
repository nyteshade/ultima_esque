//! Barrels stacked in a yard or on a quay: three on end, one laid across them, one on
//! its side.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::cargo::barrel;
use crate::landmark::kit::Kit;
use crate::landmark::palette::{DARK_TIMBER, TIMBER};

/// Radius of a barrel's head and its height, in metres: a 36-gallon beer barrel, 20 in
/// across the head and 2 ft 9 in tall.
const BARREL: (f64, f64) = (0.25, 0.84);

/// Where the three barrels on end stand: metres east and south.
const STANDING: [(f64, f64); 3] = [(-0.32, -0.2), (0.32, -0.2), (0.0, 0.36)];

/// Where the barrel on its side lies, metres east and south, and its bearing.
const LYING: (f64, f64, f64) = (1.0, 0.25, 0.4);

/// How far a barrel bulges at its bilge beyond its head, as a share. Same value as
/// `BILGE` in `landmark/cargo.rs`.
const BILGE: f64 = 1.14;

/// Builds the stack.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let oak = Paint::new(TIMBER, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let (head, height) = BARREL;
  let fat = head * BILGE;

  for (number, (east, south)) in STANDING.into_iter().enumerate() {
    kit.collide(Collider::round(east, south, fat, height));
    barrel(
      &mut kit,
      Vec3::new(east, 0.0, south),
      head,
      height,
      if number == 1 { &dark } else { &oak },
    );
  }

  // One laid across the three, and one on its side on the ground, chocked.
  let laid = |at: Vec3, turn: f64| {
    Frame::IDENTITY
      .moved(Vec3::Y * (-height / 2.0))
      .turned_about(Vec3::X, FRAC_PI_2)
      .turned_y(turn)
      .moved(at)
  };

  kit.within(laid(Vec3::new(0.0, height + fat, 0.0), FRAC_PI_2));
  barrel(&mut kit, Vec3::ZERO, head, height, &oak);
  kit.within(laid(Vec3::new(LYING.0, fat, LYING.1), LYING.2));
  barrel(&mut kit, Vec3::ZERO, head, height, &dark);
  kit.outside();
  kit.collide(Collider::round(LYING.0, LYING.1, height / 2.0, fat * 2.0));

  if kit.is_close() {
    for side in [-1.0, 1.0] {
      let chock = Vec3::new(LYING.0, 0.0, LYING.1)
        + Vec3::new(LYING.2.cos(), 0.0, -LYING.2.sin()) * (side * fat * 0.8);

      kit.turned_box([0.12, 0.07, 0.3], chock, LYING.2, &dark);
    }
  }

  kit.finish()
}
