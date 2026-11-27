//! One limb of a tree's skeleton.

use crate::math::Vec3;

/// One limb: the trunk, a bough, a branch or a twig, as a line of points with the limb's
/// radius at each.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Limb {
  /// Points along the limb from where it leaves its parent to its tip, each with the
  /// radius there, in metres.
  pub(super) path: Vec<(Vec3, f64)>,
  /// How many forks it is from the trunk: 0 is the trunk itself.
  pub(super) order: u32,
}

impl Limb {
  /// The limb with only `keep` of its spans, evenly chosen, always with its foot and its
  /// tip: the same limb drawn more coarsely.
  pub(super) fn thinned(&self, keep: usize) -> Vec<(Vec3, f64)> {
    let spans = self.path.len().saturating_sub(1);
    let keep = keep.clamp(1, spans.max(1));

    (0..=keep)
      .filter_map(|step| self.path.get(step * spans / keep).copied())
      .collect()
  }
}
