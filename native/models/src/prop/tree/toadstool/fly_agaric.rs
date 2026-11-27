//! The red toadstool: `toadstool_a`.

use crate::prop::tree::palette::{TOADSTOOL_RED, TOADSTOOL_STEM};

use super::kind::Toadstool;

/// A fly agaric (*Amanita muscaria*): a scarlet cap 8 to 20 cm across, domed and then
/// flat, strewn with the white warts of its veil; crowded white gills; a white stem as
/// tall as the cap is wide, with a hanging ring two thirds of the way up and a bulb at
/// its foot.
pub(super) const FLY_AGARIC: Toadstool = Toadstool {
  // The reference clump's largest cap is 15 cm across, which with its stem makes the
  // 16 cm of the species' reference height.
  cap_radius: 0.075,
  dome: 0.5,
  umbo: 0.0,
  stem_height: 1.6,
  // A stem 1.5 to 2.5 cm through under a 15 cm cap.
  stem_radius: 0.14,
  bulb: 0.3,
  ring: (0.68, 0.17),
  // A fly agaric has well over a hundred gills; every second one is drawn.
  gills: 56,
  warts: 18,
  wart: (0.07, 0.6),
  cap: TOADSTOOL_RED,
  wart_color: TOADSTOOL_STEM,
  pale: TOADSTOOL_STEM,
};
