//! What climate a settlement stands in. Mirrors `climateOf` and `climateAround` in
//! `renderer/interiors/climate.js`; its `REGIONAL` table is in `regional_style.rs`.

use crate::rules_error::RulesError;
use crate::terrain_id_at::terrain_id_at;
use world::{Manifest, WorldSampler};

/// A climate a settlement can stand in. Mirrors the `Climate` typedef in climate.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Climate {
  /// Neither hot nor cold. Here a settlement picks a style of its own.
  Temperate,
  /// Desert and savanna.
  Arid,
  /// Tundra and taiga.
  Boreal,
  /// Snow.
  Cold,
  /// Jungle.
  Tropic,
}

impl Climate {
  /// The climate's name as climate.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Temperate => "temperate",
      Self::Arid => "arid",
      Self::Boreal => "boreal",
      Self::Cold => "cold",
      Self::Tropic => "tropic",
    }
  }
}

/// Which climate each kind of surrounding country gives a settlement. Same entries as
/// `BY_TERRAIN` in climate.js; any country not listed is temperate.
const BY_TERRAIN: [(&str, Climate); 6] = [
  ("desert", Climate::Arid),
  ("savanna", Climate::Arid),
  ("snow", Climate::Cold),
  ("tundra", Climate::Boreal),
  ("taiga", Climate::Boreal),
  ("jungle", Climate::Tropic),
];

/// Country that says nothing about the climate: water, which is the same everywhere, and
/// the roads and fields a settlement makes for itself. Same values as `NO_SAY` in
/// climate.js.
const NO_SAY: [&str; 8] = [
  "water",
  "deep_water",
  "shallows",
  "river",
  "road",
  "bridge",
  "farmland",
  "yard",
];

/// A settlement's own ground, which is looked past: it says where the settlement is, not
/// what country it is in. Same value as `OWN_GROUND` in climate.js.
const OWN_GROUND: &str = "yard";

/// How many times as far out the look goes along one line before giving up, when what
/// it finds is the settlement's own ground: three, which from the ring's 3 tiles is 9,
/// past the wall of the largest place there is. Same value as `MOST_LOOKS` in
/// climate.js.
const MOST_LOOKS: u8 = 3;

/// Where to look around a settlement, in tiles, to learn what country it stands in, as
/// `(dx, dy)`. Same values as `RING` in climate.js.
const RING: [(f64, f64); 8] = [
  (3.0, 0.0),
  (-3.0, 0.0),
  (0.0, 3.0),
  (0.0, -3.0),
  (2.5, 2.5),
  (-2.5, -2.5),
  (2.5, -2.5),
  (-2.5, 2.5),
];

/// Works out what climate a settlement stands in from the country around it: the
/// climate most of the terrain IDs in `around` share, leaving out water, roads and
/// fields, or temperate if nothing else is left. When two climates share the lead, the
/// one met first wins, as it does in the JavaScript.
///
/// The IDs are catalog names such as `desert`. Any country not listed counts as
/// temperate, whatever it is called.
pub fn climate_of(around: &[&str]) -> Climate {
  let mut votes: Vec<(Climate, usize)> = Vec::new();

  for terrain in around {
    if NO_SAY.contains(terrain) {
      continue;
    }

    let climate = BY_TERRAIN
      .iter()
      .find(|(id, _)| id == terrain)
      .map_or(Climate::Temperate, |(_, climate)| *climate);

    match votes.iter_mut().find(|(voted, _)| *voted == climate) {
      Some((_, count)) => *count += 1,
      None => votes.push((climate, 1)),
    }
  }

  let mut winner: Option<(Climate, usize)> = None;

  for (climate, count) in votes {
    if winner.is_none_or(|(_, most)| count > most) {
      winner = Some((climate, count));
    }
  }

  winner.map_or(Climate::Temperate, |(climate, _)| climate)
}

/// Works out what climate a point on the map stands in, from the country at eight
/// places around it. `x` and `y` are the point, in tiles.
///
/// # Errors
///
/// A [`RulesError`] when there is no terrain to read at one of the places: a coordinate
/// is not finite, or the grid names a terrain the manifest does not list. The
/// JavaScript throws a `RangeError` there.
pub fn climate_around(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  x: f64,
  y: f64,
) -> Result<Climate, RulesError> {
  let around = RING
    .iter()
    .map(|(dx, dy)| {
      let mut terrain = OWN_GROUND;

      for look in 1..=MOST_LOOKS {
        if terrain != OWN_GROUND {
          break;
        }

        let times = f64::from(look);

        terrain = terrain_id_at(manifest, sampler, x + dx * times, y + dy * times)?;
      }

      Ok::<&str, RulesError>(terrain)
    })
    .collect::<Result<Vec<_>, _>>()?;

  Ok(climate_of(&around))
}
