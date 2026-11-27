//! A tilt-yard quintain: a post with a pivoting arm, a shield at one end to strike
//! with the lance and a sandbag at the other to punish a slow rider.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::prism;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, IRON, POST_BROWN, ROPE};
use crate::landmark::sack::sack;

/// Side and height of the post, in metres: the arm turns 2.4 m up, the height of a
/// mounted man's couched lance.
const POST: (f64, f64) = (0.22, 2.4);

/// Half the length of the arm, in metres, and its width and depth.
const ARM: (f64, f64, f64) = (1.5, 0.1, 0.12);

/// Width and height of the shield, in metres, and its thickness: a heater shield of
/// boards.
const SHIELD: (f64, f64, f64) = (0.55, 0.7, 0.03);

/// Colour of the shield's paint: the red a target is given.
const SHIELD_RED: [u8; 3] = [0x9a, 0x2c, 0x24];

/// How far below the arm the sandbag hangs, in metres, and its size as a share of a
/// full sack: 30 lb of sand.
const BAG: (f64, f64) = (0.55, 0.45);

/// How far the arm stands turned from square, in radians: left where the last blow
/// swung it.
const SWUNG: f64 = 0.35;

/// Builds the quintain.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);
  let pivot = Vec3::Y * POST.1;

  kit.collide(Collider::rect(0.0, 0.0, POST.0 / 2.0, POST.0 / 2.0, POST.1));
  kit.timber_at([POST.0, POST.1, POST.0], Vec3::ZERO, &post);
  kit.within(Frame::IDENTITY.turned_y(SWUNG).moved(pivot));
  kit.timber_at([ARM.0 * 2.0, ARM.2, ARM.1], Vec3::Y * 0.02, &dark);

  // The shield, hung from the arm's east end, facing south.
  let (wide, tall, thick) = SHIELD;
  let heater = [
    (-wide / 2.0, 0.0),
    (wide / 2.0, 0.0),
    (wide / 2.0, -tall * 0.45),
    (0.0, -tall),
    (-wide / 2.0, -tall * 0.45),
  ];
  let top = Vec3::new(ARM.0 - wide / 2.0, 0.0, 0.0);

  kit.add(
    &prism(
      &heater,
      top + Vec3::Z * (ARM.1 / 2.0 + thick),
      top + Vec3::Z * (ARM.1 / 2.0),
      Vec3::Y,
    ),
    &Paint::new(SHIELD_RED, Surface::Wood),
    Shading::Flat,
  );

  // The sandbag, on a rope from the west end.
  let hang = Vec3::new(-ARM.0 + 0.1, 0.0, 0.0);
  let bag = hang - Vec3::Y * (BAG.0 + crate::landmark::sack::SACK_HEIGHT * BAG.1);

  sack(&mut kit, &Frame::at(bag), BAG.1, 0.9);

  if !kit.is_horizon() {
    kit.rod(
      (
        bag + Vec3::Y * (crate::landmark::sack::SACK_HEIGHT * BAG.1 * 0.9),
        0.008,
      ),
      (hang, 0.008),
      THIN_SIDES,
      &Paint::new(ROPE, Surface::Cloth),
    );
  }

  kit.outside();

  if kit.is_close() {
    // The iron pin the arm turns on.
    kit.rod(
      (pivot - Vec3::Y * 0.05, 0.025),
      (pivot + Vec3::Y * (ARM.2 + 0.08), 0.025),
      ROUND_SIDES,
      &Paint::new(IRON, Surface::Metal),
    );
  }

  kit.finish()
}
