//! Every prop model the terrain catalog names.

/// One prop model, named as the world file's manifest names it. The variants are the
/// keys of `BUILDERS` in `renderer/models/props/index.js`, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PropSpecies {
  /// A fir: `conifer_a`.
  ConiferA,
  /// A tall spruce: `conifer_b`.
  ConiferB,
  /// A snow-laden fir: `conifer_snow_a`.
  ConiferSnowA,
  /// A round-crowned broadleaf, an oak: `broadleaf_a`.
  BroadleafA,
  /// A broadleaf with a divided crown, a beech or an ash: `broadleaf_b`.
  BroadleafB,
  /// A tall rainforest tree: `jungle_a`.
  JungleA,
  /// A flat-topped acacia: `acacia_a`.
  AcaciaA,
  /// A coconut palm: `palm_a`.
  PalmA,
  /// A fern: `fern_a`.
  FernA,
  /// A columnar cactus with arms: `cactus_a`.
  CactusA,
  /// A stand of kelp: `kelp_a`.
  KelpA,
  /// A branching coral: `coral_a`.
  CoralA,
  /// A dome coral: `coral_b`.
  CoralB,
  /// A round shrub: `shrub_a`.
  ShrubA,
  /// A shrub of three clumps: `shrub_b`.
  ShrubB,
  /// A small rock: `rock_a`.
  RockA,
  /// A low, wide rock: `rock_b`.
  RockB,
  /// A boulder: `boulder_a`.
  BoulderA,
  /// A dark rock with a glowing core, in volcanic country: `ember_rock_a`.
  EmberRockA,
  /// A short tuft of grass: `tuft_a`.
  TuftA,
  /// A fuller tuft of grass: `tuft_b`.
  TuftB,
  /// A tuft of dry grass: `drytuft_a`.
  DryTuftA,
  /// A clump of reeds: `reed_a`.
  ReedA,
  /// A clump of wheat: `wheat_a`.
  WheatA,
  /// A haystack: `haystack_a`.
  HaystackA,
  /// A dead tree: `deadtree_a`.
  DeadTreeA,
  /// A fallen log: `log_a`.
  LogA,
  /// A tree stump: `stump_a`.
  StumpA,
  /// Red toadstools: `toadstool_a`.
  ToadstoolA,
  /// Tan toadstools: `toadstool_b`.
  ToadstoolB,
}

impl PropSpecies {
  /// Every prop model, in the order of `BUILDERS` in `renderer/models/props/index.js`.
  pub const ALL: [Self; 30] = [
    Self::ConiferA,
    Self::ConiferB,
    Self::ConiferSnowA,
    Self::BroadleafA,
    Self::BroadleafB,
    Self::JungleA,
    Self::AcaciaA,
    Self::PalmA,
    Self::FernA,
    Self::CactusA,
    Self::KelpA,
    Self::CoralA,
    Self::CoralB,
    Self::ShrubA,
    Self::ShrubB,
    Self::RockA,
    Self::RockB,
    Self::BoulderA,
    Self::EmberRockA,
    Self::TuftA,
    Self::TuftB,
    Self::DryTuftA,
    Self::ReedA,
    Self::WheatA,
    Self::HaystackA,
    Self::DeadTreeA,
    Self::LogA,
    Self::StumpA,
    Self::ToadstoolA,
    Self::ToadstoolB,
  ];

  /// The model's name in the world file's manifest.
  #[must_use]
  pub fn model_id(self) -> &'static str {
    match self {
      Self::ConiferA => "conifer_a",
      Self::ConiferB => "conifer_b",
      Self::ConiferSnowA => "conifer_snow_a",
      Self::BroadleafA => "broadleaf_a",
      Self::BroadleafB => "broadleaf_b",
      Self::JungleA => "jungle_a",
      Self::AcaciaA => "acacia_a",
      Self::PalmA => "palm_a",
      Self::FernA => "fern_a",
      Self::CactusA => "cactus_a",
      Self::KelpA => "kelp_a",
      Self::CoralA => "coral_a",
      Self::CoralB => "coral_b",
      Self::ShrubA => "shrub_a",
      Self::ShrubB => "shrub_b",
      Self::RockA => "rock_a",
      Self::RockB => "rock_b",
      Self::BoulderA => "boulder_a",
      Self::EmberRockA => "ember_rock_a",
      Self::TuftA => "tuft_a",
      Self::TuftB => "tuft_b",
      Self::DryTuftA => "drytuft_a",
      Self::ReedA => "reed_a",
      Self::WheatA => "wheat_a",
      Self::HaystackA => "haystack_a",
      Self::DeadTreeA => "deadtree_a",
      Self::LogA => "log_a",
      Self::StumpA => "stump_a",
      Self::ToadstoolA => "toadstool_a",
      Self::ToadstoolB => "toadstool_b",
    }
  }

  /// The prop model with this name in the manifest, or `None` for a name there is no
  /// model for.
  #[must_use]
  pub fn from_model_id(id: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|species| species.model_id() == id)
  }
}
