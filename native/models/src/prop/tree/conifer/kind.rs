//! How one kind of conifer grows.

use crate::prop::tree::timber::{Bark, Foot};

/// How much farther apart the lowest whorls are than the mean, and the highest nearer,
/// as a share: a leader grows 30 to 60 cm a year in its prime and half that once the
/// tree nears its height.
const LOW_WHORLS_WIDER: f64 = 0.3;

/// One kind of conifer: a single straight leader with a whorl of boughs for every year
/// of its growth. Lengths are metres on a tree of the species' reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Conifer {
  /// Height of the whole tree.
  pub(super) height: f64,
  /// Radius of the trunk at breast height.
  pub(super) trunk_radius: f64,
  /// Height of the lowest living whorl.
  pub(super) crown_foot: f64,
  /// Length of the longest boughs, those of the lowest whorls.
  pub(super) crown_radius: f64,
  /// How the boughs shorten up the tree: their length goes as the way left to the top
  /// to this power. 1 is a straight-sided cone, less a fuller one.
  pub(super) taper: f64,
  /// Distance from one whorl to the next: a year's growth of the leader.
  pub(super) whorl_spacing: f64,
  /// How many boughs a whorl has.
  pub(super) whorl: usize,
  /// How far above level a bough leaves the trunk in the lowest whorl and in the
  /// highest, in degrees (negative hangs).
  pub(super) pitch_degrees: (f64, f64),
  /// How far a bough's end sags below its line, as a share of its length.
  pub(super) sag: f64,
  /// How far a bough's tip turns back up, as a share of its length.
  pub(super) upturn: f64,
  /// Distance from one branchlet to the next along a side of a bough.
  pub(super) branchlet_spacing: f64,
  /// Length of the longest branchlets, as a share of their bough's length.
  pub(super) branchlet_share: f64,
  /// How far a branchlet hangs, as metres of "down" added to each metre.
  pub(super) hang: f64,
  /// Length of a needle.
  pub(super) needle: f64,
  /// Length of a twig of the last year or two, which with its needles is one card.
  pub(super) twig: f64,
  /// Distance from one twig to the next along a side of a branchlet.
  pub(super) twig_spacing: f64,
  /// A branchlet's twigs stand in three ranks: to its left, to its right and off the
  /// plane of the bough. This is how far off, in degrees: above the bough for a fir,
  /// whose shoots sweep upward, below it (negative) for a spruce, whose shoots hang.
  pub(super) rank_degrees: f64,
  /// How many boughs stand between one whorl and the next: the weaker shoots a conifer
  /// puts out along the year's growth.
  pub(super) between_whorls: usize,
  /// The trunk's bark.
  pub(super) bark: Bark,
  /// The trunk's foot.
  pub(super) foot: Foot,
  /// Needle colours as sRGB bytes: the old needles low in the crown, those of its
  /// middle, and the young ones at its top and at the ends of twigs.
  pub(super) needles: [[u8; 3]; 3],
  /// How deep snow lies on the boughs, in metres; 0 for none.
  pub(super) snow: f64,
}

impl Conifer {
  /// How far up the crown a height is: 0 at the lowest whorl, 1 at the top.
  pub(super) fn rise(&self, height: f64) -> f64 {
    ((height - self.crown_foot) / (self.height - self.crown_foot).max(f64::MIN_POSITIVE))
      .clamp(0.0, 1.0)
  }

  /// The distance from one whorl to the next `rise` of the way up the crown, in
  /// metres: the leader grew fastest in the tree's prime, whose whorls are now low in
  /// the crown, and grows less each year as the tree nears its height.
  pub(super) fn spacing_at(&self, rise: f64) -> f64 {
    self.whorl_spacing * (1.0 + LOW_WHORLS_WIDER * (1.0 - 2.0 * rise))
  }

  /// Length of a bough that leaves the trunk at `height` metres.
  pub(super) fn reach(&self, height: f64) -> f64 {
    self.crown_radius * (1.0 - self.rise(height)).powf(self.taper)
  }
}
