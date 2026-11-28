//! Every kind of living thing there is.

use crate::detail::Detail;

use super::bone::Bone;
use super::life_mesh::LifeMesh;
use super::life_model::LifeModel;
use super::person::{person, person_bones};
use super::quadruped::{quadruped, quadruped_bones_of};
use super::small::{
  bat, bat_bones, bird, bird_bones, butterfly, butterfly_bones, firefly, firefly_bones, fish,
  fish_bones, gull, gull_bones, hen, hen_bones, rabbit, rabbit_bones, rat, rat_bones,
};
use super::species::Species;

/// A kind of living thing, each one mesh with its bones: a renderer uploads each kind
/// once and draws every one of it from that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LifeKind {
  /// A person: townsfolk, travellers, farmhands and the avatar itself, told apart by
  /// their dyes and pieces.
  Person,
  /// A four-footed animal.
  Beast(Species),
  /// A rabbit.
  Rabbit,
  /// A bird on the wing.
  Bird,
  /// A gull at rest.
  Gull,
  /// A bat.
  Bat,
  /// A fish.
  Fish,
  /// A hen.
  Hen,
  /// A rat.
  Rat,
  /// A butterfly.
  Butterfly,
  /// A firefly.
  Firefly,
}

impl LifeKind {
  /// Every kind, in the order of their numbers.
  pub const ALL: [Self; 18] = [
    Self::Person,
    Self::Beast(Species::Cattle),
    Self::Beast(Species::Sheep),
    Self::Beast(Species::Antelope),
    Self::Beast(Species::MuskOx),
    Self::Beast(Species::RedDeer),
    Self::Beast(Species::Elk),
    Self::Beast(Species::Camel),
    Self::Beast(Species::Mule),
    Self::Rabbit,
    Self::Bird,
    Self::Gull,
    Self::Bat,
    Self::Fish,
    Self::Hen,
    Self::Rat,
    Self::Butterfly,
    Self::Firefly,
  ];

  /// The kind's number: its place in [`LifeKind::ALL`].
  #[must_use]
  pub fn number(self) -> usize {
    Self::ALL.iter().position(|kind| *kind == self).unwrap_or(0)
  }

  /// A short name for the kind, for the catalog.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Person => "person",
      Self::Beast(species) => species.name(),
      Self::Rabbit => "rabbit",
      Self::Bird => "bird",
      Self::Gull => "gull",
      Self::Bat => "bat",
      Self::Fish => "fish",
      Self::Hen => "hen",
      Self::Rat => "rat",
      Self::Butterfly => "butterfly",
      Self::Firefly => "firefly",
    }
  }

  /// The kind's bones, each after the one it hangs from.
  #[must_use]
  pub fn bones(self) -> Vec<Bone> {
    match self {
      Self::Person => person_bones(),
      Self::Beast(species) => quadruped_bones_of(species),
      Self::Rabbit => rabbit_bones(),
      Self::Bird => bird_bones(),
      Self::Gull => gull_bones(),
      Self::Bat => bat_bones(),
      Self::Fish => fish_bones(),
      Self::Hen => hen_bones(),
      Self::Rat => rat_bones(),
      Self::Butterfly => butterfly_bones(),
      Self::Firefly => firefly_bones(),
    }
  }

  /// The kind's mesh at one level of detail, in its own space at rest. `number` tells one
  /// person from the next, and is ignored by every other kind.
  #[must_use]
  pub fn mesh(self, detail: Detail, number: u64) -> LifeMesh {
    match self {
      Self::Person => person(detail, number, false),
      Self::Beast(species) => quadruped(species, detail),
      Self::Rabbit => rabbit(detail),
      Self::Bird => bird(detail),
      Self::Gull => gull(detail),
      Self::Bat => bat(detail),
      Self::Fish => fish(detail),
      Self::Hen => hen(detail),
      Self::Rat => rat(detail),
      Self::Butterfly => butterfly(detail),
      Self::Firefly => firefly(detail),
    }
  }

  /// The kind at every step of detail, at `quality` (1 is the stock budget). `number`
  /// tells one person from the next, and is ignored by every other kind.
  #[must_use]
  pub fn model(self, quality: f64, number: u64) -> LifeModel {
    LifeModel::build(quality, self.bones(), |detail| self.mesh(detail, number))
  }
}
