//! Who the use key speaks to.

use crate::weather::outlook::DRIVEN_IN;

/// How many hours on the skip key moves the clock. Same value as `SKIP_HOURS` in
/// key-bindings.js.
pub const SKIP_HOURS: f64 = 2.0;

/// What a traveller's place across the map is multiplied by to choose what they say.
/// Same value as `HAIL_X`.
const HAIL_X: f64 = 3.0;

/// The same for their place down the map. Same value as `HAIL_Y`.
const HAIL_Y: f64 = 5.0;

/// The calling of someone met on the road, who has no post. Same value as in
/// `spokenTo`.
const TRAVELLER: &str = "traveller";

/// Someone met out in the world: where they stand, in tiles, and their post if they
/// have one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Met {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// Their post; `None` for a traveller.
  pub trade: Option<&'static str>,
}

/// Who is spoken to: the number that chooses their words and their calling, both as
/// `interiors::small_talk` takes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hailed {
  /// The number that chooses what they say.
  pub who: f64,
  /// Their calling.
  pub trade: &'static str,
}

/// The daylight people at work outdoors go by, from how hard it is falling and how
/// much daylight there is, both 0–1: none in weather that has driven them in.
pub fn working_daylight(fall: f64, day: f64) -> f64 {
  if fall < DRIVEN_IN { day } else { 0.0 }
}

/// The number that chooses what someone met at a place, in tiles, says.
pub fn hail_number(x: f64, y: f64) -> f64 {
  x * HAIL_X + y * HAIL_Y
}

/// Decides what the use key does out of everything it could do: who is spoken to, or
/// `None` to use the door or entrance, or whoever the place itself puts at hand.
///
/// Out in the world, a traveller within hail or someone at their work is spoken to
/// unless the avatar is standing at a place's entrance (`doorway`), which comes first.
/// Inside a place, or in the air, there is nobody of the open world to speak to.
/// `bystander` finds whoever is at their work near the avatar, and is only asked with
/// no traveller near.
pub fn spoken_to(
  inside: bool,
  flying: bool,
  doorway: bool,
  traveller: Option<Met>,
  bystander: impl FnOnce() -> Option<Met>,
) -> Option<Hailed> {
  if inside || flying {
    return None;
  }

  let met = traveller.or_else(bystander)?;

  (!doorway).then(|| Hailed {
    who: hail_number(met.x, met.y),
    trade: met.trade.unwrap_or(TRAVELLER),
  })
}
