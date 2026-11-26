//! Tufts of grass: `tuft_a`, `tuft_b` and `drytuft_a`.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};

use super::arc::Arc;
use super::blade::blade;
use super::dice::Dice;
use super::parts::Parts;
use super::thinning::Thinning;

/// What sets one kind of tuft apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TuftLook {
  /// How many blades it has up close.
  blades: usize,
  /// Its size.
  pub(super) size: PropSize,
  /// The most a blade leans from upright at its root, in radians.
  lean: f64,
  /// Blade colours, used in turn, as sRGB bytes.
  colors: &'static [[u8; 3]],
}

/// A short tuft of meadow grass. Twice the six blades of `tuft_a` in
/// `renderer/models/props/index.js`, each a third as wide; its colours and its lean of
/// 0.35 are that model's. Meadow grasses in leaf stand 0.15–0.8 m (red fescue to
/// cocksfoot); 0.4 m at the catalog's 0.7–1.5 gives 0.28–0.6 m.
pub(super) const TUFT_A: TuftLook = TuftLook {
  blades: 12,
  size: PropSize {
    reference_height: 0.4,
    real_range: (0.15, 0.8),
    catalog_scale: (0.7, 1.5),
  },
  lean: 0.35,
  colors: &[[0x7f, 0xae, 0x4c], [0x6c, 0x9a, 0x42]],
};

/// A fuller tuft. Colours and the 0.45 lean of `tuft_b` in index.js, with eighteen
/// blades for its eight. A tussock of rough grass stands 0.2–1 m; 0.55 m at 0.7–1.5
/// gives 0.39–0.83 m.
pub(super) const TUFT_B: TuftLook = TuftLook {
  blades: 18,
  size: PropSize {
    reference_height: 0.55,
    real_range: (0.2, 1.0),
    catalog_scale: (0.7, 1.5),
  },
  lean: 0.45,
  colors: &[[0x8b, 0xb5, 0x56], [0x9b, 0xbf, 0x5e], [0x76, 0xa5, 0x48]],
};

/// A tuft of dry steppe grass. Colours and the 0.4 lean of `drytuft_a` in index.js.
/// Bunchgrasses of dry country (feather grass, needle grass) stand 0.2–1.2 m; 0.6 m at
/// the catalog's 0.6–1.5 gives 0.36–0.9 m.
pub(super) const DRY_TUFT_A: TuftLook = TuftLook {
  blades: 18,
  size: PropSize {
    reference_height: 0.6,
    real_range: (0.2, 1.2),
    catalog_scale: (0.6, 1.5),
  },
  lean: 0.4,
  colors: &[[0xc9, 0xb5, 0x6a], [0xb8, 0xa2, 0x57], [0xd6, 0xc4, 0x7c]],
};

/// Width of a blade at its root, as a share of the tuft's height: a 2.5 cm blade on a
/// half-metre tuft. A real blade is under a centimetre; one blade here stands for the
/// three or four that grow from one shoot.
const BLADE_WIDTH_SHARE: f64 = 0.05;

/// How far the midrib of a blade sits below its edges, as a share of its width: a
/// shallow V, as a grass blade is folded.
const FOLD_SHARE: f64 = 0.3;

/// How far from the middle of the tuft a blade may root, as a share of its height.
const ROOT_SPREAD_SHARE: f64 = 0.1;

/// The shortest blade, as a share of the tallest. Same value as the `0.7` in
/// `renderer/models/props/tuft.js`, less a little so the outline is ragged.
const SHORTEST_SHARE: f64 = 0.6;

/// The least a blade leans, as a share of the tuft's most.
const LEAST_LEAN_SHARE: f64 = 0.2;

/// How much further a blade has turned from upright by its tip, as a multiple of its
/// lean at the root: it droops under its own weight.
const DROOP: f64 = 1.6;

/// How much one tuft's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one blade's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.1;

/// Sets a tuft's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 101;

/// A tuft of grass: blades rooted close together, leaning out and drooping.
pub(super) fn tuft(look: &TuftLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let thinning = Thinning::of(look.blades, detail);
  let width = height * BLADE_WIDTH_SHARE * thinning.widen;
  let start = dice.angle();

  for (at, color) in (0..thinning.count).zip(look.colors.iter().cycle()) {
    let turn = start + TAU * (real(at) + dice.between(0.0, 1.0)) / real(thinning.count);
    let out = Vec3::Z.turned_y(turn);
    let lean = look.lean * dice.between(LEAST_LEAN_SHARE, 1.0);
    let arc = Arc {
      root: out * (height * dice.between(0.0, ROOT_SPREAD_SHARE)),
      out,
      length: height * dice.between(SHORTEST_SHARE, 1.0),
      lean,
      bend: lean * DROOP,
    };
    let fold = if thinning.fine {
      width * FOLD_SHARE
    } else {
      0.0
    };
    let paint =
      Paint::new(*color, Surface::Leaf).toned(dice.between(1.0 - TONE_SPREAD, 1.0 + TONE_SPREAD));

    parts.sheet(blade(&arc, width, fold, thinning.steps), paint, true);
  }

  parts.grown_to(height)
}
