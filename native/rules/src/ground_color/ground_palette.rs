//! The colours of one world's ground. Mirrors `createGroundPalette` in
//! `renderer/terrain/ground-color.js`.

use world::Manifest;

use super::ground_made::GroundMade;
use crate::color::{Rgb, srgb_to_linear};
use crate::rules_error::RulesError;

/// Bare ploughed earth. Same value as `fallow` in ground-color.js.
const FALLOW: [u8; 3] = [0x6b, 0x52, 0x36];

/// Mud at the edge of a marsh pool. Same value as `mud` in ground-color.js.
const MUD: [u8; 3] = [0x4a, 0x47, 0x32];

/// Packed earth of a worn road. Same value as `track` in ground-color.js.
const TRACK: [u8; 3] = [0x8f, 0x76, 0x50];

/// Beach and shallow seabed. Same value as `sand` in ground-color.js.
const SAND: [u8; 3] = [0xcd, 0xbd, 0x8c];

/// Deep seabed. Same value as `deep` in ground-color.js.
const DEEP: [u8; 3] = [0x10, 0x31, 0x4f];

/// Steep slopes. Same value as `rock` in ground-color.js.
const ROCK: [u8; 3] = [0x6d, 0x67, 0x5f];

/// High, level ground. Same value as `snow` in ground-color.js.
const SNOW: [u8; 3] = [0xec, 0xeb, 0xe6];

/// Patches of drier, yellower growth. Same value as `dry` in ground-color.js.
const DRY: [u8; 3] = [0xa3, 0x9a, 0x58];

/// Sand at the waterline. Same value as `wet` in ground-color.js.
const WET: [u8; 3] = [0x8f, 0x83, 0x64];

/// The line where the sea meets the land. Same value as `foam` in ground-color.js.
const FOAM: [u8; 3] = [0xee, 0xf3, 0xf2];

/// The terrain that glows with heat. Same value as the `'lava'` in ground-color.js.
const MOLTEN_TERRAIN: &str = "lava";

/// The road terrain. Same value as the `'road'` in ground-color.js.
const ROAD_TERRAIN: &str = "road";

/// The marsh terrain. Same value as the `'swamp'` in ground-color.js.
const BOG_TERRAIN: &str = "swamp";

/// The field terrain. Same value as the `'farmland'` in ground-color.js.
const FARM_TERRAIN: &str = "farmland";

/// The colours the ground is drawn with, in linear light, and what each terrain's ground
/// is made of. A terrain index is a position in the manifest's `terrains`.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundPalette {
  /// Ground colour per terrain index.
  pub terrain: Vec<Rgb>,
  /// What each terrain's ground is made of.
  pub surface: Vec<GroundMade>,
  /// Index of the terrain that glows with heat, if the world has one.
  pub molten: Option<usize>,
  /// Index of the road terrain, if the world has one.
  pub road: Option<usize>,
  /// Index of the marsh terrain, if the world has one.
  pub bog: Option<usize>,
  /// Index of the field terrain, if the world has one.
  pub farm: Option<usize>,
  /// Bare ploughed earth.
  pub fallow: Rgb,
  /// Mud at the edge of a marsh pool.
  pub mud: Rgb,
  /// Packed earth of a worn road.
  pub track: Rgb,
  /// Beach and shallow seabed.
  pub sand: Rgb,
  /// Deep seabed.
  pub deep: Rgb,
  /// Steep slopes.
  pub rock: Rgb,
  /// High, level ground.
  pub snow: Rgb,
  /// Patches of drier, yellower growth.
  pub dry: Rgb,
  /// Sand at the waterline.
  pub wet: Rgb,
  /// The line where the sea meets the land.
  pub foam: Rgb,
}

impl GroundPalette {
  /// Builds the ground palette of a world from its manifest.
  ///
  /// # Errors
  ///
  /// [`RulesError::World`] when a terrain's colour is not written as `#rrggbb`.
  pub fn new(manifest: &Manifest) -> Result<Self, RulesError> {
    let index_of = |id: &str| {
      manifest
        .terrains
        .iter()
        .position(|terrain| terrain.id == id)
    };

    Ok(Self {
      terrain: manifest
        .terrains
        .iter()
        .map(|terrain| Ok(srgb_to_linear(terrain.color_rgb()?)))
        .collect::<Result<_, RulesError>>()?,
      surface: manifest
        .terrains
        .iter()
        .map(|terrain| GroundMade::of_terrain(&terrain.id))
        .collect(),
      molten: index_of(MOLTEN_TERRAIN),
      road: index_of(ROAD_TERRAIN),
      bog: index_of(BOG_TERRAIN),
      farm: index_of(FARM_TERRAIN),
      fallow: srgb_to_linear(FALLOW),
      mud: srgb_to_linear(MUD),
      track: srgb_to_linear(TRACK),
      sand: srgb_to_linear(SAND),
      deep: srgb_to_linear(DEEP),
      rock: srgb_to_linear(ROCK),
      snow: srgb_to_linear(SNOW),
      dry: srgb_to_linear(DRY),
      wet: srgb_to_linear(WET),
      foam: srgb_to_linear(FOAM),
    })
  }
}
