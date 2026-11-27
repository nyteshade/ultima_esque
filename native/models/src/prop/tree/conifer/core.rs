//! The dark core of a conifer's crown: the old shoots near the trunk.

use rules::color::{Rgb, scale};

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::prop::tree::leaf::Leaf;

use super::bough::{Bough, FOOT_WIND, INNER_LIGHT, NORMAL_UP_AND_OUT};
use super::kind::Conifer;

/// How far out along its bough the old shoots of the crown's core reach, as a share of
/// the bough's length: two thirds. Nearer the trunk the shoots are seven to ten
/// years old, crowded, upright and drooping every way, and in the shade of the crown.
const CORE_REACH: f64 = 0.65;

/// How tall the old shoots of a bough's inner half stand and hang about it, as a share
/// of the distance from one whorl to the next: a third over it, since the kite they
/// are drawn as is full depth only at its widest, so that the core of a crown seen
/// from the side is closed by them and shows no sky.
const CORE_DEPTH: f64 = 1.3;

/// How far below the bough the middle of its old shoots hangs, as a share of their
/// depth: a quarter. Old shoots droop.
const CORE_DROOP: f64 = 0.25;

/// How bright the old shoots of the core are beside the needles at the inner end of a
/// bough's living sprays: they are deeper in the crown's shade.
const CORE_LIGHT: f64 = 0.7;

/// Adds the old shoots of `bough`'s inner part to `mesh`: one card standing on edge
/// along the bough from the trunk to [`CORE_REACH`] of its length, as deep as a whorl's
/// year of growth, painted the oldest needles in the crown's shade (`colors` are the
/// bough's needles at its foot and its end). Every bough of a crown together is what
/// closes a conifer's inside seen from the side: a dark core of needles in place of a
/// smooth cone, ragged where boughs are missing.
pub(super) fn add_core(mesh: &mut Mesh, kind: &Conifer, bough: &Bough, colors: (Rgb, Rgb)) {
  let (foot, end) = (bough.at(kind, 0.0).0, bough.at(kind, CORE_REACH).0);
  let along = (end - foot).unit_or(bough.out);
  let length = (end - foot).length();
  let up = (Vec3::Y - along * along.y).unit_or(Vec3::Y);
  let depth = kind.spacing_at(bough.rise) * CORE_DEPTH;
  let lit = (Vec3::Y * NORMAL_UP_AND_OUT.0 + bough.out * NORMAL_UP_AND_OUT.1).unit_or(Vec3::Y);

  if length <= 0.0 {
    return;
  }

  Leaf {
    base: foot - up * (depth * CORE_DROOP),
    along,
    face: along.cross(up),
    length,
    width: depth,
    fold: 0.0,
    normal: lit,
    color: scale(colors.0, INNER_LIGHT * CORE_LIGHT),
    wind: (foot.y / kind.height).clamp(0.0, 1.0).powi(2) * FOOT_WIND,
  }
  .add_to(mesh);
}
