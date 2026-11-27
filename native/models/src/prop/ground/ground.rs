//! Which small prop is which: the model and the size of each.

use crate::detail::Detail;
use crate::model::Model;
use crate::prop::{Prop, PropSize, PropSpecies};

use super::cactus::{self, cactus};
use super::coral_branch::{self, coral_branch};
use super::coral_dome::{self, coral_dome};
use super::ember_rock::{self, ember_rock};
use super::fern::{self, fern};
use super::haystack::{self, haystack};
use super::kelp::{self, kelp};
use super::reed::REED_A;
use super::rock::rock;
use super::rock_look::{BOULDER_A, ROCK_A, ROCK_B};
use super::shrub::shrub;
use super::shrub_look::{SHRUB_A, SHRUB_B};
use super::stalks::stand;
use super::tuft::tuft;
use super::tuft_look::{DRY_TUFT_A, TUFT_A, TUFT_B};
use super::wheat::WHEAT_A;

/// The model of a small prop, or `None` for a species this area does not build (the
/// trees and deadwood).
pub(in crate::prop) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  Some(match prop.species {
    PropSpecies::FernA => fern(prop, detail),
    PropSpecies::CactusA => cactus(prop, detail),
    PropSpecies::KelpA => kelp(prop, detail),
    PropSpecies::CoralA => coral_branch(prop, detail),
    PropSpecies::CoralB => coral_dome(prop, detail),
    PropSpecies::ShrubA => shrub(&SHRUB_A, prop, detail),
    PropSpecies::ShrubB => shrub(&SHRUB_B, prop, detail),
    PropSpecies::RockA => rock(&ROCK_A, prop, detail),
    PropSpecies::RockB => rock(&ROCK_B, prop, detail),
    PropSpecies::BoulderA => rock(&BOULDER_A, prop, detail),
    PropSpecies::EmberRockA => ember_rock(prop, detail),
    PropSpecies::TuftA => tuft(&TUFT_A, prop, detail),
    PropSpecies::TuftB => tuft(&TUFT_B, prop, detail),
    PropSpecies::DryTuftA => tuft(&DRY_TUFT_A, prop, detail),
    PropSpecies::ReedA => stand(&REED_A, prop, detail),
    PropSpecies::WheatA => stand(&WHEAT_A, prop, detail),
    PropSpecies::HaystackA => haystack(prop, detail),
    _ => return None,
  })
}

/// The size of a small prop, or `None` for a species this area does not build.
pub(in crate::prop) fn size(species: PropSpecies) -> Option<PropSize> {
  Some(match species {
    PropSpecies::FernA => fern::SIZE,
    PropSpecies::CactusA => cactus::SIZE,
    PropSpecies::KelpA => kelp::SIZE,
    PropSpecies::CoralA => coral_branch::SIZE,
    PropSpecies::CoralB => coral_dome::SIZE,
    PropSpecies::ShrubA => SHRUB_A.size,
    PropSpecies::ShrubB => SHRUB_B.size,
    PropSpecies::RockA => ROCK_A.size,
    PropSpecies::RockB => ROCK_B.size,
    PropSpecies::BoulderA => BOULDER_A.size,
    PropSpecies::EmberRockA => ember_rock::SIZE,
    PropSpecies::TuftA => TUFT_A.size,
    PropSpecies::TuftB => TUFT_B.size,
    PropSpecies::DryTuftA => DRY_TUFT_A.size,
    PropSpecies::ReedA => REED_A.size,
    PropSpecies::WheatA => WHEAT_A.size,
    PropSpecies::HaystackA => haystack::SIZE,
    _ => return None,
  })
}
