//! A stone tomb chest with an effigy on its lid.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::shape::{ball, capsule};

use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::stone_of;
use super::super::piece::Piece;
use super::super::piece_extent::{TOMB_HEIGHT, TOMB_LENGTH, TOMB_WIDTH};

/// Colour of the chest's stone. Same value as the chest in
/// `renderer/interiors/furniture/tomb.js`.
const CHEST: [u8; 3] = [0x8a, 0x85, 0x7b];

/// Colour of the lid's stone. Same value as the lid in tomb.js.
const LID: [u8; 3] = [0x9a, 0x95, 0x8b];

/// Colour of the effigy's stone. Same value as the slab on the lid in tomb.js, a shade
/// paler so the figure reads against the lid.
const EFFIGY: [u8; 3] = [0xa6, 0xa1, 0x97];

/// Height of the plinth the chest stands on, in metres.
const PLINTH: f64 = 0.1;

/// How far the chest is set in from the plinth and the lid all round, in metres. Same
/// proportion as the 1.1 m chest under the 1.25 m lid in tomb.js.
const SET_IN: f64 = 0.075;

/// Height of the top of the lid, in metres: the chest and lid of tomb.js, 0.86 m, less
/// what the effigy needs to lie within the tomb's 0.9 m.
const LID_TOP: f64 = 0.72;

/// Thickness of the lid, in metres. Same value as in tomb.js, near enough.
const LID_THICKNESS: f64 = 0.12;

/// How far the pilasters between the chest's panels stand proud, in metres.
const PILASTER: f64 = 0.03;

/// Width of a pilaster, in metres.
const PILASTER_WIDTH: f64 = 0.1;

/// How many panels each long side of the chest has.
const PANELS: usize = 4;

/// Length of the effigy from crown to heel, in metres: a knight of 1.7 m.
const FIGURE: f64 = 1.7;

/// Width of the effigy at the shoulders, in metres.
const SHOULDERS: f64 = 0.48;

/// Radius of the effigy's head, in metres.
const HEAD: f64 = 0.1;

/// Width of the effigy's two feet together, as a share of its shoulders.
const FEET_SHARE: f64 = 0.45;

/// Length of the upturned feet along the figure, as a share of its length: the soles
/// stand up at the end of the slab.
const FEET_LENGTH: f64 = 0.05;

/// Sides of the effigy's rounded parts up close.
const SIDES: usize = 10;

/// A tomb chest: a plinth, a panelled chest, a heavy lid and, lying on it with its head
/// to the north, the worn effigy of whoever is inside.
pub(in crate::furniture) fn tomb(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &stone_of(CHEST));

    return;
  }

  let (chest_width, chest_length) = (TOMB_WIDTH - SET_IN * 2.0, TOMB_LENGTH - SET_IN * 2.0);
  let chest_top = LID_TOP - LID_THICKNESS;
  let chest = stone_of(CHEST);

  kit.worn(&chest, [TOMB_WIDTH, PLINTH, TOMB_LENGTH], Vec3::ZERO);
  kit.worn(
    &chest,
    [chest_width, chest_top - PLINTH, chest_length],
    Vec3::Y * PLINTH,
  );
  kit.worn(
    &stone_of(LID),
    [TOMB_WIDTH, LID_THICKNESS, TOMB_LENGTH],
    Vec3::Y * chest_top,
  );

  if kit.shows(PILASTER) {
    for at in 0..=PANELS {
      let z = chest_length * (crate::number::real(at) / crate::number::real(PANELS) - 0.5);
      let z = z.clamp(
        -(chest_length - PILASTER_WIDTH) / 2.0,
        (chest_length - PILASTER_WIDTH) / 2.0,
      );

      for side in [-1.0, 1.0] {
        kit.worn(
          &chest,
          [PILASTER * 2.0, chest_top - PLINTH, PILASTER_WIDTH],
          Vec3::new(side * chest_width / 2.0, PLINTH, z),
        );
      }
    }
  }

  if kit.shows(HEAD) {
    effigy(kit);
  }
}

/// The figure on the lid: head on a stone pillow, body under a long surcoat, hands
/// folded on the breast, feet together.
fn effigy(kit: &mut Kit) {
  let carved = stone_of(EFFIGY);
  let room = TOMB_HEIGHT - LID_TOP;
  let crown = -FIGURE / 2.0;
  let sides = kit.detail.sides(SIDES);
  // A rounded form lying along z, fitted into a box on the lid.
  let lying = |width: f64, height: f64, from: f64, to: f64| {
    let form = capsule(1.0, FORM_LENGTH, sides, FORM_RINGS)
      .placed(&Frame::IDENTITY.turned_about(Vec3::X, FRAC_PI_2));

    fitted(
      form,
      Vec3::new(-width / 2.0, LID_TOP, from),
      Vec3::new(width / 2.0, LID_TOP + height, to),
    )
  };

  kit.worn(
    &carved,
    [SHOULDERS, room * PILLOW.0, HEAD * PILLOW.1],
    Vec3::new(0.0, LID_TOP, crown + HEAD),
  );
  kit.solid(
    ball(HEAD, kit.detail.cuts(HEAD_CUTS)).moved(Vec3::new(
      0.0,
      LID_TOP + room - HEAD,
      crown + HEAD,
    )),
    &carved,
    Shading::Round,
  );

  for (width, height, from, to) in FORMS {
    kit.solid(
      lying(
        SHOULDERS * width,
        room * height,
        crown + FIGURE * from,
        crown + FIGURE * to,
      ),
      &carved,
      Shading::Round,
    );
  }

  kit.worn(
    &carved,
    [
      SHOULDERS * FEET_SHARE,
      room * FEET_HEIGHT,
      FIGURE * FEET_LENGTH,
    ],
    Vec3::new(0.0, LID_TOP, crown + FIGURE * (1.0 - FEET_LENGTH / 2.0)),
  );
}

/// The stone pillow under the head: its height as a share of the room over the lid, and
/// its length in head radii.
const PILLOW: (f64, f64) = (0.3, 3.0);

/// How many times the head's ball is cut finer up close.
const HEAD_CUTS: u32 = 2;

/// The rounded forms the body is carved as, each (width as a share of the shoulders,
/// height as a share of the room over the lid, where it starts and where it ends as
/// shares of the figure's length from the crown): the chest, the legs under the
/// surcoat, and the hands folded on the breast.
const FORMS: [(f64, f64, f64, f64); 3] = [
  (1.0, 0.85, 0.11, 0.55),
  (0.8, 0.7, 0.45, 0.95),
  (0.35, 1.0, 0.24, 0.34),
];

/// Height of the upturned feet, as a share of the room over the lid.
const FEET_HEIGHT: f64 = 0.9;

/// How long the form each part of the body is fitted from is, in its own radii, before
/// it is fitted: a capsule twice as long as it is wide.
const FORM_LENGTH: f64 = 4.0;

/// How many bands each rounded end of a form is cut into.
const FORM_RINGS: usize = 2;
