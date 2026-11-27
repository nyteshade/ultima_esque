//! What there is to hear inside a place.

use super::cold::{life_in_the_cold, rain_heard};
use crate::audio::sound_scene::SoundScene;
use crate::audio::underfoot::Underfoot;
use crate::interiors::hours::abed;

/// Words in a place's name that mark it as underground: a stone floor, torches on the
/// walls, and no weather heard falling. Same values as `/cavern|crypt/` in listener.js.
const UNDERGROUND: [&str; 2] = ["cavern", "crypt"];

/// Words in a place's name that mark it as one where the household sleeps, and banks the
/// fire at night. Same values as `/cottage|barracks/`.
const SLEPT_IN: [&str; 2] = ["cottage", "barracks"];

/// How much birdsong and insect noise a yard under the sky has, 0–1. Same value as
/// `YARD_LIFE`.
const YARD_LIFE: f64 = 0.4;

/// How much fire the torches underground are, 0–1. Same value as the `0.25`.
const TORCH_FIRE: f64 = 0.25;

/// How much fire a hearth is, 0–1: it fills a room. Same value as the `0.8`.
const HEARTH_FIRE: f64 = 0.8;

/// With everyone abed the fire is banked down by this share and only ticks over. Same
/// value as the `0.6`.
const BANKED_SHARE: f64 = 0.6;

/// What the listener inside a place is told: the place, how fast the avatar walks, and
/// the weather and hour, which other rules own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IndoorListener<'title> {
  /// True for a walled yard or other place under the open sky.
  pub outdoor: bool,
  /// The place's name, in which the rule looks for the words that mark its kind.
  pub title: &'title str,
  /// How fast the avatar is walking, in meters per second.
  pub speed: f64,
  /// How hard rain or snow is falling, 0–1.
  pub fall: f64,
  /// How hard the wind blows, 0–1.
  pub wind: f64,
  /// How much daylight there is, 0–1.
  pub day: f64,
  /// The hour of the day, 0–24.
  pub hour: f64,
  /// True where rain falls as snow, which is silent on a roof and in a yard as it is in
  /// the open.
  pub freezing: bool,
  /// True where the place's plan has a hearth, the only fire a roofed room is heard to
  /// have: a room without one has none to crackle.
  pub hearth: bool,
}

/// Whether a place's name has any of these words in it, as the JavaScript's patterns
/// test: anywhere in the name, in the same case.
fn named(title: &str, words: &[&str]) -> bool {
  words.iter().any(|word| title.contains(word))
}

/// Describes what there is to hear inside a place, for the soundscape.
#[must_use]
pub fn listen_indoors(room: &IndoorListener<'_>) -> SoundScene {
  let open = room.outdoor;
  let underground = named(room.title, &UNDERGROUND);
  // A hearth fills a room, and a room without one has no fire. Underground there are
  // only torches on the walls.
  let fire = if open {
    0.0
  } else if underground {
    TORCH_FIRE
  } else if !room.hearth {
    0.0
  } else if named(room.title, &SLEPT_IN) {
    // Where the household sleeps the fire is banked at night and only ticks over.
    HEARTH_FIRE * (1.0 - BANKED_SHARE * abed(room.hour))
  } else {
    HEARTH_FIRE
  };

  SoundScene {
    speed: room.speed,
    on_foot: true,
    surface: if open {
      Underfoot::Dirt
    } else if underground {
      Underfoot::Stone
    } else {
      Underfoot::Wood
    },
    // Below ground there is no roof for rain to drum on, and none is heard.
    rain: if underground && !open {
      0.0
    } else {
      rain_heard(room.fall, room.freezing)
    },
    wind: if open { room.wind } else { 0.0 },
    surf: 0.0,
    underwater: false,
    sheltered: !open,
    day: room.day,
    life: if open {
      life_in_the_cold(YARD_LIFE, room.freezing, room.day)
    } else {
      0.0
    },
    fire,
    frogs: false,
    chorus: 0.0,
  }
}
