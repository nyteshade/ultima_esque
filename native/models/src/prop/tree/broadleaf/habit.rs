//! How one kind of broadleaf tree grows.

use crate::prop::tree::timber::{Bark, Foot};

/// The habit of a broadleaf: every figure its trunk, limbs, crown and leaves are grown
/// from. Lengths are metres on a tree of the species' reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Habit {
  /// Height of the whole tree.
  pub(super) height: f64,
  /// Radius of the trunk at breast height (1.3 m).
  pub(super) trunk_radius: f64,
  /// Height at which the first heavy limb leaves the trunk.
  pub(super) fork_height: f64,
  /// How far the trunk's top stands off its foot, as a share of its length: the lean.
  pub(super) lean: f64,
  /// How far the trunk carries on above the fork as a leader, as a share of the way from
  /// the fork to the top of the crown: 0 for a tree that divides wholly into limbs.
  pub(super) leader: f64,
  /// How many heavy limbs leave the trunk.
  pub(super) limbs: usize,
  /// The angle a heavy limb leaves at, in degrees from upright.
  pub(super) limb_degrees: f64,
  /// How long a heavy limb grows before it divides, as a share of the way to the
  /// crown's outline in its direction.
  pub(super) limb_share: f64,
  /// The share of the trunk's cross-section left to the leader and limbs at the fork,
  /// against its cross-section at breast height: the trunk's own taper.
  pub(super) fork_taper: f64,
  /// Height of the crown's widest part.
  pub(super) crown_middle: f64,
  /// How far the crown reaches sideways from the trunk.
  pub(super) crown_radius: f64,
  /// Height of the lowest leaves.
  pub(super) crown_foot: f64,
  /// How far the crown's outline swells and hollows, as a share of its radius.
  pub(super) lumpiness: f64,
  /// How deep the leafy shell is: nothing new grows nearer the crown's middle than this
  /// share of the way out, the shade in which a tree sheds its branches.
  pub(super) shade_depth: f64,
  /// The sine of the steepest angle below level, seen from the crown's middle, at which
  /// anything grows: the crown is hollow beneath that.
  pub(super) floor: f64,
  /// How many points of light the crown grows toward up close: what sets how finely it
  /// branches.
  pub(super) lights: usize,
  /// Length of one step of growth, a twig's internode.
  pub(super) step: f64,
  /// How far off a point of light draws a shoot toward it.
  pub(super) reach: f64,
  /// How near a shoot must come to a point of light to have taken it.
  pub(super) taken: f64,
  /// How strongly a shoot keeps its parent's direction against the pull of the light, as
  /// a weight beside the pull's 1: 0 is a gnarled oak, 1 a straight-limbed ash.
  pub(super) straightness: f64,
  /// How far a limb's end sags below where it grew, as a share of the crown's radius, at
  /// the crown's edge: the sag grows as the square of the distance out.
  pub(super) droop: f64,
  /// How far the last steps of a twig turn up toward the light, in metres at its tip.
  pub(super) upturn: f64,
  /// The power in the pipe model: a stem's radius to this power is the sum of its
  /// branches' radii to this power.
  pub(super) pipe: f64,
  /// The trunk's bark.
  pub(super) bark: Bark,
  /// The trunk's foot.
  pub(super) foot: Foot,
  /// How far a surface root runs from the trunk, as a multiple of the trunk's radius;
  /// 0 for none (a buttress is all foot).
  pub(super) root_run: f64,
  /// Bark colour, as sRGB bytes.
  pub(super) bark_color: [u8; 3],
  /// The leaves.
  pub(super) leaves: Leaves,
  /// How many lianas hang from the crown.
  pub(super) lianas: usize,
}

/// The leaves of one kind of broadleaf.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Leaves {
  /// How many leaf cards the crown carries up close.
  pub(super) count: usize,
  /// Length of a leaf (or leaflet), in metres.
  pub(super) length: f64,
  /// Width of a leaf as a share of its length.
  pub(super) slender: f64,
  /// How many leaves stand together at a shoot's end.
  pub(super) cluster: usize,
  /// Length of the stalk the leaves of a cluster stand along in pairs, in metres: the
  /// rachis of a compound leaf such as an ash's. 0 for leaves that all spring from the
  /// shoot's end.
  pub(super) rachis: f64,
  /// How far from its twig a cluster may stand, in metres: the length of the leafy
  /// shoots of the year, which are too thin to draw.
  pub(super) shoot: f64,
  /// How far a leaf stands off its shoot's line, in degrees: 90 lies flat in a
  /// rosette, less points forward along the shoot.
  pub(super) splay_degrees: f64,
  /// How far leaves hang below where they point, as a share of a metre of "down" added
  /// to each metre.
  pub(super) hang: f64,
  /// Colour in full light, as sRGB bytes.
  pub(super) color: [u8; 3],
  /// Colour of the youngest leaves, as sRGB bytes.
  pub(super) young: [u8; 3],
}
