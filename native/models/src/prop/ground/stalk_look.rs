//! What sets one kind of tall stalked grass apart from another.

use crate::prop::PropSize;

/// One kind of stalked grass: reed, wheat. Lengths are in metres on a stand of the
/// reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StalkLook {
  /// How many stalks stand together at the stock quality.
  pub(super) stalks: usize,
  /// Its size.
  pub(super) size: PropSize,
  /// Radius of the patch of ground the stalks root in.
  pub(super) foot: f64,
  /// The most a stalk leans from upright at its foot, in radians.
  pub(super) lean: f64,
  /// How much further a stalk has turned by its top, as a multiple of its lean: the
  /// weight of the head bows it.
  pub(super) bow: f64,
  /// Thickness of a stalk.
  pub(super) stalk_width: f64,
  /// How many joints divide a stalk up close.
  pub(super) internodes: usize,
  /// How many leaves a stalk carries.
  pub(super) leaves: usize,
  /// The lowest and highest a leaf leaves its stalk, as shares of the stalk's length.
  pub(super) leaf_span: (f64, f64),
  /// Length of a leaf.
  pub(super) leaf_length: f64,
  /// Width of a leaf at its root.
  pub(super) leaf_width: f64,
  /// How far from upright a leaf leaves its stalk, in radians.
  pub(super) leaf_lean: f64,
  /// How much further a leaf has turned by its tip, in radians.
  pub(super) leaf_droop: f64,
  /// Length of the head.
  pub(super) head_length: f64,
  /// Width of one card of the head.
  pub(super) head_width: f64,
  /// How far the head turns over along its length, in radians.
  pub(super) head_droop: f64,
  /// How many cards the head is drawn as: two crossed for an ear, more fanned out for a
  /// plume's branches.
  pub(super) head_cards: usize,
  /// How far a card of the head strays from the head's own line, in radians either way.
  pub(super) head_fan: f64,
  /// How many bristles stand from the head.
  pub(super) awns: usize,
  /// Length of a bristle.
  pub(super) awn_length: f64,
  /// Colour of a stalk at its foot, as sRGB bytes.
  pub(super) foot_color: [u8; 3],
  /// Colour of a stalk at its top, as sRGB bytes.
  pub(super) top_color: [u8; 3],
  /// Colour of the leaves, as sRGB bytes.
  pub(super) leaf_color: [u8; 3],
  /// Colour of the head, as sRGB bytes.
  pub(super) head_color: [u8; 3],
}
