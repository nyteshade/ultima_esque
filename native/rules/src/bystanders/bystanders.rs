//! Who is within speaking distance of a point. Mirrors `createBystanders` in
//! bystanders.js.

use super::angler_of::angler_of;
use super::bystander::Bystander;
use super::farmhands_of::farmhands_of;
use super::fields::REACH;
use super::lightkeeper_of::lightkeeper_of;
use super::miller_of::miller_of;
use super::trade::Trade;
use std::cell::OnceCell;
use world::js_number::hypot;
use world::wrap::nearest_wrapped_delta;
use world::{Manifest, WorldSampler};

/// How close the avatar must come to someone to speak to them, in meters. Same value as
/// `EARSHOT` in bystanders.js.
const EARSHOT: f64 = 2.6;

/// A landmark farther than its fields' reach plus this, in tiles, on either axis is not
/// looked at: nobody of its own stands that far out. Same value as `BEYOND_FIELDS` in
/// bystanders.js.
const BEYOND_FIELDS: f64 = 4.0;

/// Farmhands are in the fields only while there is more daylight than this, 0–1. Same
/// value as the `0.69` in `createBystanders`.
const FARMHANDS_FROM: f64 = 0.69;

/// Anglers, millers and lighthouse keepers stay while there is more daylight than this,
/// 0–1: till dusk. Same value as the `0.32` in `createBystanders`.
const OTHERS_FROM: f64 = 0.32;

/// Keeps track of the people who stand about the open world at their work, so the
/// avatar can speak to them.
///
/// The JavaScript version returns a closure that remembers each landmark's people the
/// first time it comes near; this holds the same memory and [`Bystanders::near`] is the
/// call.
#[derive(Debug)]
pub struct Bystanders<'world> {
  /// The world manifest, for its landmarks, tile size and sea level.
  manifest: &'world Manifest,
  /// World lookups.
  sampler: WorldSampler<'world>,
  /// Each landmark's people, in the manifest's order, worked out when first asked for.
  known: Vec<OnceCell<Vec<Bystander>>>,
  /// Speaking distance, in tiles.
  reach: f64,
}

impl<'world> Bystanders<'world> {
  /// Starts with nobody worked out yet.
  pub fn new(manifest: &'world Manifest, sampler: WorldSampler<'world>) -> Self {
    Self {
      manifest,
      sampler,
      known: manifest.landmarks.iter().map(|_| OnceCell::new()).collect(),
      reach: EARSHOT / manifest.tile_size_meters,
    }
  }

  /// Gives whoever is within speaking distance of a point, in tiles, with how much
  /// daylight there is, 0–1. Farmhands are in the fields only in full day; anglers,
  /// millers and lighthouse keepers stay till dusk.
  ///
  /// Distances are measured the nearest way round the map, so someone standing just
  /// across its seam is met like anyone else.
  pub fn near(&self, x: f64, y: f64, day: f64) -> Option<Bystander> {
    let far = f64::from(REACH) + BEYOND_FIELDS;
    let width = f64::from(self.manifest.width_tiles);
    let height = f64::from(self.manifest.height_tiles);

    for (landmark, known) in self.manifest.landmarks.iter().zip(&self.known) {
      if nearest_wrapped_delta(landmark.x, x, width).abs() > far
        || nearest_wrapped_delta(landmark.y, y, height).abs() > far
      {
        continue;
      }

      let people = known.get_or_init(|| {
        let mut people = farmhands_of(self.manifest, &self.sampler, landmark);

        people.extend(angler_of(self.manifest, &self.sampler, landmark));
        people.extend(lightkeeper_of(self.manifest, &self.sampler, landmark));
        people.extend(miller_of(self.manifest, &self.sampler, landmark));

        people
      });
      let met = people.iter().find(|person| {
        let from = if person.trade == Trade::Farmhand {
          FARMHANDS_FROM
        } else {
          OTHERS_FROM
        };

        hypot(
          nearest_wrapped_delta(person.x, x, width),
          nearest_wrapped_delta(person.y, y, height),
        ) < self.reach
          && day > from
      });

      if let Some(met) = met {
        return Some(*met);
      }
    }

    None
  }
}
