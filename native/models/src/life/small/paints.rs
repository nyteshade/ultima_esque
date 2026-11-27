//! The paints the small creatures share.

use crate::mesh::{Paint, Surface};

/// The near-white a dyed coat or plumage is painted, which its colour is multiplied by.
const DYED: [f64; 3] = [0.94, 0.94, 0.94];

/// How much darker fur and feathers are underneath.
const FUR_SHADE: f64 = 0.3;

/// The dark of an eye.
pub(super) const EYE_DARK: [u8; 3] = [0x14, 0x10, 0x0e];

/// Paint for fur or feathers that take the creature's own colour from the skin dye.
pub(super) fn dyed_fur() -> Paint {
  Paint::linear(DYED, Surface::Cloth).shaded(FUR_SHADE)
}
