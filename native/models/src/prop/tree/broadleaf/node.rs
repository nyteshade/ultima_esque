//! One joint of a growing tree.

use crate::math::Vec3;

/// One joint of a tree's skeleton: where it is and the joint it grew from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Node {
  /// Where the joint is, in metres.
  pub(super) at: Vec3,
  /// The joint it grew from: always earlier in the list. `None` for the foot.
  pub(super) parent: Option<usize>,
  /// The way the stem runs into this joint, one metre long.
  pub(super) heading: Vec3,
  /// True for a joint of the bare trunk, which grows no new shoots.
  pub(super) bare: bool,
  /// How many twig ends the stem at this joint feeds.
  pub(super) tips: f64,
  /// Radius of the stem here, in metres.
  pub(super) radius: f64,
}

impl Node {
  /// A joint at `at`, grown from `parent` along `heading`, with its thickness yet to be
  /// worked out.
  pub(super) fn new(at: Vec3, parent: Option<usize>, heading: Vec3, bare: bool) -> Self {
    Self {
      at,
      parent,
      heading,
      bare,
      tips: 0.0,
      radius: 0.0,
    }
  }
}
