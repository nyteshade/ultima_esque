//! The tan toadstool: `toadstool_b`.

use crate::prop::tree::palette::{TOADSTOOL_SCALE, TOADSTOOL_STEM, TOADSTOOL_TAN};

use super::kind::Toadstool;

/// A parasol mushroom (*Macrolepiota procera*), young: a tan cap that opens flat round
/// a dark boss, covered in concentric brown scales; free cream gills; a tall, slender
/// stem with a thick double ring and a bulbous foot.
pub(super) const PARASOL: Toadstool = Toadstool {
  cap_radius: 0.08,
  // Nearly flat when open.
  dome: 0.26,
  umbo: 0.12,
  // The slenderest stem of any common mushroom: twice the cap's radius tall.
  stem_height: 1.75,
  stem_radius: 0.09,
  bulb: 0.24,
  ring: (0.74, 0.14),
  gills: 64,
  // Scales, larger and flatter than a fly agaric's warts.
  warts: 26,
  wart: (0.09, 0.25),
  cap: TOADSTOOL_TAN,
  wart_color: TOADSTOOL_SCALE,
  pale: TOADSTOOL_STEM,
};
