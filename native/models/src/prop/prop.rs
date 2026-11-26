//! One prop as a model.

use world::PropRecord;
use world::rng::hash_ints;

use crate::detail::{Detail, Modelled};
use crate::model::Model;
use crate::number::hashable;

use super::prop_size::PropSize;
use super::species::PropSpecies;
use super::{ground, tree};

/// How many different individuals of each prop model there are. A renderer draws props
/// instanced, one buffer per (model, variant, level), so this trades variety against the
/// number of buffers and draw calls: eight keeps two neighbours of a kind from matching
/// seven times in eight, at 30 models × 8 × 4 levels = 960 small buffers.
pub const PROP_VARIANTS: u32 = 8;

/// Position steps a prop record holds across a chunk: 2^16. Same value as
/// `POSITION_STEPS` in `world::PropRecord`'s decoding.
const POSITION_STEPS: f64 = 65_536.0;

/// Mixed into the hash that picks a prop's variant, so it does not follow any other
/// choice made from the same record. Any fixed number serves.
const VARIANT_SALT: i32 = 4_271;

/// One individual of a prop model: the model and which of its [`PROP_VARIANTS`]
/// individuals it is. The record's rotation, scale and tint are applied by the renderer
/// per instance; the model is built at scale 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Prop {
  /// Which model.
  pub species: PropSpecies,
  /// Which individual, 0 to [`PROP_VARIANTS`] - 1.
  pub variant: u32,
}

impl Prop {
  /// The individual a prop record stands for: the same record is always the same tree.
  /// A record carries no seed of its own, so its place in its chunk is the seed, mixed
  /// by the world's integer hash.
  #[must_use]
  pub fn of_record(species: PropSpecies, record: &PropRecord) -> Self {
    let step = |share: f64| world::js_number::to_int32((share * POSITION_STEPS).floor());
    let mixed = hash_ints(&[
      i32::from(record.model),
      step(record.local_x),
      step(record.local_z),
      VARIANT_SALT,
    ]);

    Self {
      species,
      variant: mixed % PROP_VARIANTS,
    }
  }

  /// The seed this individual is grown from: every random choice in its model comes
  /// from the world's generator started here.
  #[must_use]
  pub fn seed(&self) -> u32 {
    hash_ints(&[
      hashable(u32::try_from(self.species as usize).unwrap_or(0)),
      hashable(self.variant % PROP_VARIANTS),
      VARIANT_SALT,
    ])
  }
}

impl PropSpecies {
  /// How big the model is, and how big the real thing gets.
  #[must_use]
  pub fn size(self) -> PropSize {
    tree::size(self)
      .or_else(|| ground::size(self))
      .unwrap_or(PropSize {
        reference_height: 1.0,
        real_range: (0.0, f64::INFINITY),
        catalog_scale: (1.0, 1.0),
      })
  }
}

impl Modelled for Prop {
  fn model(&self, detail: Detail) -> Model {
    tree::build(self, detail)
      .or_else(|| ground::build(self, detail))
      .unwrap_or_default()
  }
}
