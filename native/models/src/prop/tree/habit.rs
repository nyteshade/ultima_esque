//! How a kind of tree grows.

/// The habit of a branching tree: the figures its skeleton is grown from. Lengths are
/// metres before the finished tree is fitted to its reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Habit {
  /// Height of the whole tree.
  pub(super) height: f64,
  /// The share of the height that is bare trunk, below the first fork.
  pub(super) trunk_share: f64,
  /// Radius of the trunk at breast height.
  pub(super) trunk_radius: f64,
  /// How far the crown reaches from the trunk.
  pub(super) crown_radius: f64,
  /// How many boughs leave the top of the trunk.
  pub(super) boughs: usize,
  /// How many side branches each limb bears.
  pub(super) forks: usize,
  /// How many forks there are from trunk to twig.
  pub(super) orders: u32,
  /// How far a bough leans out from upright, in degrees.
  pub(super) spread_degrees: f64,
  /// The angle a side branch leaves its parent at, in degrees.
  pub(super) fork_degrees: f64,
  /// How strongly limbs turn upward as they grow (negative: they droop), as the share of
  /// a metre of "up" added to each metre of growth.
  pub(super) lift: f64,
  /// How much a limb wanders from straight, as a share of a metre per metre.
  pub(super) wander: f64,
  /// Nothing grows above this share of the height: 1 for a domed crown, lower for the
  /// flat top of an acacia.
  pub(super) ceiling: f64,
  /// Nothing in the crown grows below this share of the height: 0 for a crown free to
  /// droop, high for the flat underside of an acacia's parasol.
  pub(super) floor: f64,
  /// How far the trunk leans at its top, as a share of its length.
  pub(super) lean: f64,
  /// How many roots flare from the foot.
  pub(super) roots: usize,
  /// How far the roots reach, as a multiple of the trunk's radius: 4 for an oak's
  /// flare, more for a rainforest tree's buttresses.
  pub(super) root_reach: f64,
  /// Height at which the roots leave the trunk, in metres: knee height for a flare, head
  /// height for buttresses.
  pub(super) root_spring: f64,
}
