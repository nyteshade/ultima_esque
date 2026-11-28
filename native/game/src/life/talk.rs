//! Who the use key speaks to, and what they say.

use rules::Bystanders;
use rules::interiors::Air;
use rules::interiors::small_talk::small_talk;
use rules::keys::{Met, spoken_to, working_daylight};
use rules::place_rule::{person_at, talk_key};
use world::js_number::hypot;
use world::{World, WorldSampler};

use super::life_moment::LifeMoment;
use super::road_life::RoadLife;

/// Someone the avatar can speak to: the number that chooses their words, and their post.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hail {
  /// The number `small_talk` picks their words by.
  pub who: f64,
  /// Their post or calling, if they have one.
  pub trade: Option<&'static str>,
  /// How far they stand from the avatar, in meters: what decides whether E speaks to them
  /// or goes through the entrance at hand.
  pub away: f64,
}

impl Hail {
  /// What they say at the moment, by the one rule both versions follow
  /// (`rules::interiors::small_talk`).
  #[must_use]
  pub fn reply(&self, moment: &LifeMoment) -> String {
    let air = Air {
      fall: moment.fall,
      day: moment.day,
      hour: moment.hour,
    };

    small_talk(self.who, &air, self.trade)
      .unwrap_or_default()
      .to_owned()
  }
}

/// Who is near enough to the avatar to be spoken to: in the open world a traveller
/// within hail or someone at their work, as `spoken_to` decides; else, in a settlement,
/// the first of `talkers` (townsfolk and households, where they are in metres, with
/// their posts) within speaking reach, as `person_at` finds them in a place. Nobody is
/// spoken to from the air or by the free camera.
#[must_use]
pub(super) fn hail_near(
  world: &World,
  sampler: &WorldSampler<'_>,
  road: &RoadLife<'_>,
  talkers: &[([f64; 2], Option<&'static str>)],
  moment: &LifeMoment,
  flying: bool,
) -> Option<Hail> {
  if !moment.walked || flying {
    return None;
  }

  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let [x, y, _] = moment.avatar;
  let traveller = road.near(x, y).map(|spot| Met {
    x: spot.x,
    y: spot.y,
    trade: None,
  });
  let bystander = || {
    Bystanders::new(manifest, *sampler)
      .near(x, y, working_daylight(moment.fall, moment.day))
      .map(|met| Met {
        x: met.x,
        y: met.y,
        trade: Some(met.trade.id()),
      })
  };

  let met = traveller.or_else(bystander);

  if let Some(hailed) = spoken_to(false, flying, false, met, || None) {
    let away = met.map_or(f64::INFINITY, |met| {
      hypot((met.x - x) * tile, (met.y - y) * tile)
    });

    return Some(Hail {
      who: hailed.who,
      trade: Some(hailed.trade),
      away,
    });
  }

  let people: Vec<(f64, f64)> = talkers.iter().map(|([px, pz], _)| (*px, *pz)).collect();
  let found = person_at(&people, &[], x * tile, y * tile)?;
  let ([px, pz], trade) = talkers.get(found).copied()?;

  Some(Hail {
    who: talk_key(px, pz),
    trade,
    away: hypot(px - x * tile, pz - y * tile),
  })
}
