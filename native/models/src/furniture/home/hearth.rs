//! A stone fireplace with its chimney breast.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::stone;
use super::super::piece::Piece;
use super::super::piece_extent::HEARTH_DEPTH;
use super::fireplace::fireplace;

/// Colour of the hearth's light. Same value as the hearth's light in
/// `renderer/interiors/furniture/hearth.js`.
pub(in crate::furniture) const HEARTH_LIGHT: [u8; 3] = [0xff, 0x9a, 0x4a];

/// Strength of the hearth's light. Same value as in hearth.js.
pub(in crate::furniture) const HEARTH_LIGHT_POWER: f64 = 13.0;

/// How far in front of the hearth its light is put, in metres, so the jambs do not
/// shadow the room from it.
const LIGHT_REACH: f64 = 0.35;

/// Height of the hearth's light above the floor, in metres: the top of the flames. Same value as the first pass put it at.
const LIGHT_HEIGHT: f64 = 0.9;

/// Marks the light of a fire burning in a fireplace.
pub(in crate::furniture) fn hearth_light(kit: &mut Kit) {
  kit.light(
    HEARTH_LIGHT,
    HEARTH_LIGHT_POWER,
    Vec3::new(0.0, LIGHT_HEIGHT, HEARTH_DEPTH / 2.0 + LIGHT_REACH),
  );
}

/// A fireplace `width` metres wide whose breast rises to `height`, with a fire burning
/// on its firedogs.
pub(in crate::furniture) fn hearth(kit: &mut Kit, piece: &Piece, width: f64, height: f64) {
  hearth_light(kit);

  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  fireplace(kit, width, height);
}
