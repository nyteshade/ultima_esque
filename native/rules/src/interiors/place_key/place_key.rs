//! Which place a door or a landmark leads into.

use super::dungeon_style::DungeonStyle;
use super::place_kind::PlaceKind;
use crate::interiors::climate::Climate;
use crate::rules_error::RulesError;

/// The seed of a planned place whose key names none. Same value as `DEFAULT_SEED` in
/// place-key.js.
const DEFAULT_SEED: u32 = 1;

/// The first level of a dungeon: levels are numbered from 1. Same value as `FIRST_LEVEL`
/// in place-key.js.
const FIRST_LEVEL: u32 = 1;

/// Reads a whole number out of a key, or `None` if the part is not one written as a
/// template string writes a whole number: digits only, with no sign and no leading
/// zero, and no more than 32 bits hold (`hashInts` gives the seeds). A key reads back as
/// the text it was written as. Mirrors `wholeNumber` in place-key.js; `str::parse` alone
/// would also take `+7` and `007`.
fn whole_number(text: &str) -> Option<u32> {
  let plain = text.bytes().all(|byte| byte.is_ascii_digit());
  let led_by_zero = text.len() > 1 && text.starts_with('0');

  if !plain || led_by_zero {
    return None;
  }

  text.parse().ok()
}

/// The climates a key can name, in no particular order.
const CLIMATES: [Climate; 5] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

/// Names one place: a level of a dungeon, or a planned place with the seed it lays
/// itself out by. The JavaScript holds this as a string (`dungeon:cave:1234:1`,
/// `town@1234@arid`, `sanctum`), which [`PlaceKey::text`] gives and [`PlaceKey::parse`]
/// reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceKey {
  /// One level of a dungeon.
  Dungeon {
    /// What it is made of.
    style: DungeonStyle,
    /// The dungeon's seed. Every level of a dungeon shares it.
    seed: u32,
    /// Level number, from 1.
    level: u32,
  },
  /// A planned place.
  Planned {
    /// What kind of place.
    kind: PlaceKind,
    /// The seed it lays itself out by; `None` where the key names none.
    seed: Option<u32>,
    /// The climate it is built for; `None` where the key names none.
    climate: Option<Climate>,
  },
}

impl PlaceKey {
  /// The seed a planned place lays itself out by: 1 where its key names none. `None`
  /// for a dungeon.
  pub fn plan_seed(&self) -> Option<u32> {
    match self {
      Self::Dungeon { .. } => None,
      Self::Planned { seed, .. } => Some(seed.unwrap_or(DEFAULT_SEED)),
    }
  }

  /// The key as the JavaScript writes it.
  pub fn text(&self) -> String {
    match self {
      Self::Dungeon { style, seed, level } => format!("dungeon:{}:{seed}:{level}", style.id()),
      Self::Planned {
        kind,
        seed,
        climate,
      } => {
        let seed = seed.map_or(String::new(), |seed| format!("@{seed}"));
        let climate = climate.map_or(String::new(), |climate| format!("@{}", climate.id()));

        format!("{}{seed}{climate}", kind.id())
      }
    }
  }

  /// Reads a key the JavaScript wrote.
  ///
  /// # Errors
  ///
  /// [`RulesError::NoPlan`] for a key that names no dungeon and no planned place, as
  /// `readPlaceKey` in place-key.js throws; [`RulesError::MalformedKey`] for one that
  /// names one but whose style, seed, level or climate is not what such a key holds.
  pub fn parse(key: &str) -> Result<Self, RulesError> {
    let malformed = || RulesError::MalformedKey(key.to_owned());
    let by_colon: Vec<&str> = key.split(':').collect();

    if by_colon.first() == Some(&"dungeon") {
      let [_, style, seed, level] = by_colon.as_slice() else {
        return Err(malformed());
      };

      return Ok(Self::Dungeon {
        style: DungeonStyle::named(style).ok_or_else(malformed)?,
        seed: whole_number(seed).ok_or_else(malformed)?,
        level: whole_number(level)
          .filter(|level| *level >= FIRST_LEVEL)
          .ok_or_else(malformed)?,
      });
    }

    let mut parts = key.split('@');
    let kind = parts
      .next()
      .and_then(PlaceKind::named)
      .ok_or_else(|| RulesError::NoPlan(key.to_owned()))?;
    let seed = parts
      .next()
      .map(|seed| whole_number(seed).ok_or_else(malformed))
      .transpose()?;
    let climate = parts
      .next()
      .map(|name| {
        CLIMATES
          .into_iter()
          .find(|climate| climate.id() == name)
          .ok_or_else(malformed)
      })
      .transpose()?;

    if parts.next().is_some() {
      return Err(malformed());
    }

    Ok(Self::Planned {
      kind,
      seed,
      climate,
    })
  }
}
