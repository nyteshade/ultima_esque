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
  /// The point `share` of the way along the limb (0 its foot, 1 its tip), and the
  /// direction the limb runs there, one metre long.
  pub(super) fn at(&self, share: f64) -> (Vec3, Vec3) {
    let spans = self.path.len().saturating_sub(1);

    if spans == 0 {
      return (
        self.path.first().map_or(Vec3::ZERO, |station| station.0),
        Vec3::Y,
      );
    }

    let along = share.clamp(0.0, 1.0) * crate::number::real(spans);
    let span = crate::number::whole(along).min(spans - 1);
    let (from, to) = (self.path[span].0, self.path[span + 1].0);

    (
      from.lerp(to, along - crate::number::real(span)),
      (to - from).unit_or(Vec3::Y),
    )
  }

  /// The limb's tip.
  pub(super) fn tip(&self) -> Vec3 {
    self.path.last().map_or(Vec3::ZERO, |station| station.0)
  }

  /// The limb's length along its points, in metres.
  pub(super) fn length(&self) -> f64 {
    self
      .path
      .windows(2)
      .map(|pair| (pair[1].0 - pair[0].0).length())
      .sum()
  }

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
