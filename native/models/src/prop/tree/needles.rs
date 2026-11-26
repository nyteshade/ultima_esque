//! The needles of one conifer bough.

use rules::color::{Rgb, scale};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::model::Model;
use crate::number::real;

use super::leaf::Leaf;
use super::limb::Limb;

/// Pairs of needle sprays along a bough up close.
const SPRAY_PAIRS: usize = 13;

/// The share of a bough's length, from its foot, that is bare of needles.
const BARE_FOOT: f64 = 0.12;

/// Length of a needle spray at the foot of a bough, as a share of the bough's reach;
/// sprays shorten to a third of that at the tip, so the bough comes to a point.
pub(super) const SPRAY_REACH: f64 = 0.44;

/// Width of a needle spray as a share of its length.
const SPRAY_SLENDER: f64 = 0.42;

/// How far forward along the bough a spray points, beside straight out to the side.
const SPRAY_SWEEP: f64 = 0.75;

/// How far a side spray hangs, as metres of "down" per metre.
const SPRAY_DROOP: f64 = 0.22;

/// Width of the single sheet a bough is drawn as from the middle distance, as a share
/// of its reach. Same value as the `0.72` in conifer.js.
pub(super) const FROND_WIDTH: f64 = 0.72;

/// How much darker the upright sheet of a bough is than the flat one. Same value as
/// the `0.82` in `bough` in `renderer/models/foliage.js`.
const UPRIGHT_SHADE: f64 = 0.82;

/// How much of a bough's lighting normal is "up" and how much "out from the trunk".
/// Same values as the `0.8` and `0.6` in `bough` in foliage.js.
const NORMAL_UP_AND_OUT: (f64, f64) = (0.8, 0.6);

/// The lighting normal of a bough's needles: up, leaning out.
fn bough_normal(out: Vec3) -> Vec3 {
  (Vec3::Y * NORMAL_UP_AND_OUT.0 + out * NORMAL_UP_AND_OUT.1).unit_or(Vec3::Y)
}

/// Adds the needles of one bough. Up close they are pairs of sprays down its length;
/// from the middle distance, one flat sheet and one upright, as the browser version
/// draws every bough.
pub(super) fn needles(
  model: &mut Model,
  limb: &Limb,
  out: Vec3,
  reach: f64,
  colors: (Rgb, Rgb),
  detail: Detail,
) {
  let normal = bough_normal(out);

  if !detail.is_near() {
    let (foot, _) = limb.at(0.0);
    let along = (limb.tip() - foot).unit_or(out);
    let aside = along.cross(Vec3::Y).unit_or(Vec3::X);
    let sheet = |face: Vec3, width: f64, color: Rgb| Leaf {
      base: foot,
      along,
      face,
      length: (limb.tip() - foot).length(),
      width,
      fold: 0.0,
      normal,
      color,
      wind: MIDDLE_WIND,
    };

    sheet(aside.cross(along), reach * FROND_WIDTH, colors.0).add_to(&mut model.sheets);
    sheet(
      aside,
      reach * FROND_WIDTH * UPRIGHT_SHARE,
      scale(colors.1, UPRIGHT_SHADE),
    )
    .add_to(&mut model.sheets);

    return;
  }

  for pair in 0..SPRAY_PAIRS {
    let share = BARE_FOOT + (1.0 - BARE_FOOT) * real(pair) / real(SPRAY_PAIRS);
    let (at, heading) = limb.at(share);
    let aside = heading.cross(Vec3::Y).unit_or(Vec3::X);
    let length = reach * SPRAY_REACH * (1.0 - share * TIPWARD_SPRAY);

    for side in [-1.0, 1.0] {
      let along = (aside * side + heading * SPRAY_SWEEP - Vec3::Y * SPRAY_DROOP).unit_or(heading);
      let face = (Vec3::Y - along * along.y).unit_or(Vec3::Y);

      Leaf {
        base: at,
        along,
        face,
        length,
        width: length * SPRAY_SLENDER,
        fold: -SPRAY_FOLD,
        normal,
        color: colors.0,
        wind: share,
      }
      .add_to(&mut model.sheets);
    }

    // A spray along the bough's own line, standing on edge, fills the gap between the
    // pairs and gives the bough body from the side.
    Leaf {
      base: at,
      along: heading,
      face: aside,
      length: length * RIDGE_SHARE,
      width: length * SPRAY_SLENDER,
      fold: 0.0,
      normal,
      color: scale(colors.1, UPRIGHT_SHADE),
      wind: share,
    }
    .add_to(&mut model.sheets);
  }
}

/// How much shorter the sprays at a bough's tip are than at its foot, as a share.
const TIPWARD_SPRAY: f64 = 0.65;

/// How far a spray's edges hang below its midrib, as a share of its width: needles
/// hang from the twig like a roof.
const SPRAY_FOLD: f64 = 0.18;

/// Length of the on-edge spray along a bough, as a share of the side sprays'.
const RIDGE_SHARE: f64 = 0.8;

/// Width of a bough's upright sheet beside its flat one. Same proportion as in `bough`
/// in foliage.js (0.3 against 0.5).
const UPRIGHT_SHARE: f64 = 0.6;

/// How far the wind moves a bough drawn as one sheet: between its held foot and its
/// free tip.
const MIDDLE_WIND: f64 = 0.6;
