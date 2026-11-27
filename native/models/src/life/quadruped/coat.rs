//! What a four-footed animal is painted with.

use crate::mesh::{Paint, Surface};

/// How much darker a coat's underside is than its back, 0–1: the shade a body throws on
/// itself.
const COAT_SHADE: f64 = 0.35;

/// The near-white a dyed coat is painted, which the coat's colour is multiplied by.
const DYED: [f64; 3] = [0.94, 0.94, 0.94];

/// The dark of hooves, a muzzle's bare skin, a switch, an eye. Same value as `dark` in
/// grazer.js, `#2f2a25`.
pub(super) const DARK: [u8; 3] = [0x2f, 0x2a, 0x25];

/// Pale horn, as cattle and the musk ox have.
pub(super) const PALE_HORN: [u8; 3] = [0xcf, 0xc4, 0xa8];

/// Antler, browner and darker at the base.
pub(super) const ANTLER: [u8; 3] = [0x6e, 0x58, 0x42];

/// Paint for the coat, which takes the animal's coat colour.
pub(super) fn coat() -> Paint {
  Paint::linear(DYED, Surface::Cloth).shaded(COAT_SHADE)
}

/// Paint for the underparts, which take the animal's belly colour.
pub(super) fn underparts() -> Paint {
  Paint::linear(DYED, Surface::Cloth).shaded(COAT_SHADE / 2.0)
}

/// Paint for hooves, a bare muzzle and a sheep's dark face and legs.
pub(super) fn dark() -> Paint {
  Paint::new(DARK, Surface::Plain)
}
