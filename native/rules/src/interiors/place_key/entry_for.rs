//! Which place a landmark opens into.

use super::dungeon_style::DungeonStyle;
use super::place_key::PlaceKey;
use super::place_kind::PlaceKind;
use crate::interiors::climate::Climate;
use world::js_number::{round, to_int32};
use world::rng::hash_ints;

/// What a landmark's place is hashed with to give a dungeon its seed. Same value as
/// `DUNGEON_SALT` in place-key.js.
const DUNGEON_SALT: i32 = 311;

/// What a landmark's place is hashed with to give a settlement its seed. Same value as
/// `SETTLEMENT_SALT` in place-key.js.
const SETTLEMENT_SALT: i32 = 733;

/// How finely a landmark's place is told apart for its seed: in quarters of a tile. Same
/// value as `SEED_GRAIN` in place-key.js.
const SEED_GRAIN: f64 = 4.0;

/// The landmark model that opens into a place with no seed: every shrine is the same
/// inside. Same value as the key of `UNSEEDED` in place-key.js.
const SHRINE: &str = "shrine";

/// Says which place a landmark opens into, or `None` if it can't be entered. `model` is
/// the landmark's model name, `x` and `y` where it stands, in tiles, and `climate` the
/// climate it stands in, which a settlement is built for.
///
/// A cave or a ruin opens into the first level of a dungeon seeded by where it stands;
/// a shrine into the sanctum; a town, village, keep or citadel (any planned place's
/// name) into that place, seeded by where it stands.
pub fn entry_for(model: &str, x: f64, y: f64, climate: Climate) -> Option<PlaceKey> {
  let tx = to_int32(round(x * SEED_GRAIN));
  let ty = to_int32(round(y * SEED_GRAIN));

  if let Some(style) = DungeonStyle::under(model) {
    return Some(PlaceKey::Dungeon {
      style,
      seed: hash_ints(&[tx, ty, DUNGEON_SALT]),
      level: 1,
    });
  }

  if model == SHRINE {
    return Some(PlaceKey::Planned {
      kind: PlaceKind::Sanctum,
      seed: None,
      climate: None,
    });
  }

  PlaceKind::named(model).map(|kind| PlaceKey::Planned {
    kind,
    seed: Some(hash_ints(&[tx, ty, SETTLEMENT_SALT])),
    climate: Some(climate),
  })
}
