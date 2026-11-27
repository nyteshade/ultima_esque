//! What every part of a person is hung on and painted with: the bones by name, and the
//! few paints the parts share.

use rules::character::Joint;

use crate::mesh::{Paint, Surface};

/// The bones of a person, as places in its list: the joints of `rules::character`, in the
/// order of `JOINTS`, so that the ported pose drives this figure as it drives the
/// browser's.
pub(super) const BODY: usize = Joint::Body.index();
/// See [`BODY`].
pub(super) const HIPS: [usize; 2] = [Joint::Hip0.index(), Joint::Hip1.index()];
/// See [`BODY`].
pub(super) const KNEES: [usize; 2] = [Joint::Knee0.index(), Joint::Knee1.index()];
/// See [`BODY`].
pub(super) const SHOULDERS: [usize; 2] = [Joint::Shoulder0.index(), Joint::Shoulder1.index()];
/// See [`BODY`].
pub(super) const ELBOWS: [usize; 2] = [Joint::Elbow0.index(), Joint::Elbow1.index()];
/// See [`BODY`].
pub(super) const CLOAK: usize = Joint::Cloak.index();

/// Which side of the figure each limb of a pair is on: the first on its -x side, as
/// `rules::character` numbers them.
pub(super) const SIDES: [f64; 2] = [-1.0, 1.0];

/// How much darker a dyed part's underside is than its top, 0–1: the shade a sleeve or
/// a skirt's folds throw on themselves.
const CLOTH_SHADE: f64 = 0.3;

/// How much darker skin is underneath: less than cloth, which hangs in folds.
const SKIN_SHADE: f64 = 0.18;

/// The near-white a dyed part is painted, which the dye's colour is multiplied by: a
/// little under white, so a white dye still shows its shading.
const DYED: [f64; 3] = [0.94, 0.94, 0.94];

/// Paint for a part of cloth that takes its colour from a dye.
pub(super) fn dyed_cloth() -> Paint {
  Paint::linear(DYED, Surface::Cloth).shaded(CLOTH_SHADE)
}

/// Paint for skin, which takes its colour from the skin dye.
pub(super) fn skin() -> Paint {
  Paint::linear(DYED, Surface::Plain).shaded(SKIN_SHADE)
}

/// Paint for worn leather in its own colour: boots, belt, satchel. Same colour as the
/// browser figure's `leather`, `#3a2a1e`.
pub(super) fn leather() -> Paint {
  Paint::new(LEATHER, Surface::Plain).shaded(CLOTH_SHADE)
}

/// Worn leather, as sRGB bytes. Same value as `leather` in character.js.
pub(super) const LEATHER: [u8; 3] = [0x3a, 0x2a, 0x1e];

/// Paint for iron: a buckle, a hoe's blade, a lantern's frame, a helm.
pub(super) fn iron() -> Paint {
  Paint::new(IRON, Surface::Metal)
}

/// Worked iron, as sRGB bytes: dark and a little warm.
const IRON: [u8; 3] = [0x5a, 0x58, 0x56];

/// Paint for seasoned wood: a hoe's shaft, a spear's.
pub(super) fn ash_wood() -> Paint {
  Paint::new(ASH, Surface::Wood)
}

/// Seasoned ash, as sRGB bytes.
const ASH: [u8; 3] = [0x8a, 0x6e, 0x4a];
