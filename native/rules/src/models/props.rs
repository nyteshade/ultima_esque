//! The prop models there are: which builder makes each and whether it has foliage.
//! Mirrors `renderer/models/props/catalog.js`. A prop record's model number is a place in
//! the manifest's `models` list, and the ID found there is looked up here.

/// Which builder makes a prop model. Mirrors the `shape` of a `PropKind` in catalog.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropShape {
  /// A tiered evergreen. `conifer` in catalog.js.
  Conifer,
  /// A trunk under one or more round crowns. `broadleaf` there.
  Broadleaf,
  /// A leaning trunk with fronds. `palm` there.
  Palm,
  /// A low spray of fronds. `fern` there.
  Fern,
  /// A ribbed column with arms. `cactus` there.
  Cactus,
  /// Tall weed that grows from the seabed. `kelp` there.
  Kelp,
  /// Coral that branches. `branchCoral` there.
  BranchCoral,
  /// Coral in a dome. `domeCoral` there.
  DomeCoral,
  /// A low bush. `shrub` there.
  Shrub,
  /// A stone of any size. `rock` there.
  Rock,
  /// A clump of grass, reed or grain. `tuft` there.
  Tuft,
  /// A stack of hay. `haystack` there.
  Haystack,
  /// A bare dead tree. `deadTree` there.
  DeadTree,
  /// A log lying on the ground. `fallenLog` there.
  FallenLog,
  /// What is left of a felled tree. `stump` there.
  Stump,
  /// A cluster of toadstools. `toadstools` there.
  Toadstools,
}

impl PropShape {
  /// The builder's name as catalog.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Conifer => "conifer",
      Self::Broadleaf => "broadleaf",
      Self::Palm => "palm",
      Self::Fern => "fern",
      Self::Cactus => "cactus",
      Self::Kelp => "kelp",
      Self::BranchCoral => "branchCoral",
      Self::DomeCoral => "domeCoral",
      Self::Shrub => "shrub",
      Self::Rock => "rock",
      Self::Tuft => "tuft",
      Self::Haystack => "haystack",
      Self::DeadTree => "deadTree",
      Self::FallenLog => "fallenLog",
      Self::Stump => "stump",
      Self::Toadstools => "toadstools",
    }
  }
}

/// What one prop model is. Mirrors the `PropKind` typedef in catalog.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropKind {
  /// Which builder makes the model.
  pub shape: PropShape,
  /// True if the model has leaf, needle or frond cards, drawn with the foliage material
  /// and given a cast of leaf colour of their own (`prop_instances::leaf_tint`).
  pub leafy: bool,
}

/// A model with foliage.
const fn leafy(shape: PropShape) -> PropKind {
  PropKind { shape, leafy: true }
}

/// A model with none.
const fn bare(shape: PropShape) -> PropKind {
  PropKind {
    shape,
    leafy: false,
  }
}

/// Every prop model ID the terrain catalog names. Same entries as `PROP_KINDS` in
/// catalog.js, in its order.
pub const PROP_KINDS: [(&str, PropKind); 30] = [
  ("conifer_a", leafy(PropShape::Conifer)),
  ("conifer_b", leafy(PropShape::Conifer)),
  ("conifer_snow_a", leafy(PropShape::Conifer)),
  ("broadleaf_a", leafy(PropShape::Broadleaf)),
  ("broadleaf_b", leafy(PropShape::Broadleaf)),
  ("jungle_a", leafy(PropShape::Broadleaf)),
  ("acacia_a", leafy(PropShape::Broadleaf)),
  ("palm_a", leafy(PropShape::Palm)),
  ("fern_a", leafy(PropShape::Fern)),
  ("cactus_a", bare(PropShape::Cactus)),
  ("kelp_a", leafy(PropShape::Kelp)),
  ("coral_a", bare(PropShape::BranchCoral)),
  ("coral_b", bare(PropShape::DomeCoral)),
  ("shrub_a", leafy(PropShape::Shrub)),
  ("shrub_b", leafy(PropShape::Shrub)),
  ("rock_a", bare(PropShape::Rock)),
  ("rock_b", bare(PropShape::Rock)),
  ("boulder_a", bare(PropShape::Rock)),
  ("ember_rock_a", bare(PropShape::Rock)),
  ("tuft_a", bare(PropShape::Tuft)),
  ("tuft_b", bare(PropShape::Tuft)),
  ("drytuft_a", bare(PropShape::Tuft)),
  ("reed_a", bare(PropShape::Tuft)),
  ("wheat_a", bare(PropShape::Tuft)),
  ("haystack_a", bare(PropShape::Haystack)),
  ("deadtree_a", bare(PropShape::DeadTree)),
  ("log_a", bare(PropShape::FallenLog)),
  ("stump_a", bare(PropShape::Stump)),
  ("toadstool_a", bare(PropShape::Toadstools)),
  ("toadstool_b", bare(PropShape::Toadstools)),
];

/// Says what a prop model is, by its ID in the manifest. `None` for an ID no builder
/// knows, where `buildPropModels` in the JavaScript throws `No prop model for "<id>"`:
/// a world that names one cannot be drawn, and its loader should refuse it by name.
pub fn prop_kind(id: &str) -> Option<PropKind> {
  PROP_KINDS
    .iter()
    .find(|(known, _)| *known == id)
    .map(|(_, kind)| *kind)
}
