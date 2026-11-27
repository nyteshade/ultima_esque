//! A stone fireplace with its chimney breast.

use super::super::kit::Kit;
use super::super::palette::stone;
use super::super::piece::Piece;
use super::fire_bed::fire_flame;
use super::fireplace::fireplace;

/// Colour of the hearth's light. Same value as the hearth's light in
/// `renderer/interiors/furniture/hearth.js`.
pub(in crate::furniture) const HEARTH_LIGHT: [u8; 3] = [0xff, 0x9a, 0x4a];

/// Strength of the hearth's light. Same value as in hearth.js.
pub(in crate::furniture) const HEARTH_LIGHT_POWER: f64 = 13.0;

/// Marks the light of a fire burning in a fireplace `width` metres wide, at the foot of
/// its flames on the embers.
pub(in crate::furniture) fn hearth_light(kit: &mut Kit, width: f64) {
  let (flame, foot) = fire_flame(width);

  kit.light(HEARTH_LIGHT, HEARTH_LIGHT_POWER, flame, foot);
}

/// A fireplace `width` metres wide whose breast rises to `height`, with a fire burning
/// on its firedogs.
pub(in crate::furniture) fn hearth(kit: &mut Kit, piece: &Piece, width: f64, height: f64) {
  hearth_light(kit, width);

  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  fireplace(kit, width, height);
}
