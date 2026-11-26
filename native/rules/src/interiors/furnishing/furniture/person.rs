//! Someone who lives or works in a room. Mirrors `renderer/interiors/furniture/person.js`.

use crate::interiors::furnishing::{Collider, Item, Made, Palette, Person};

/// Half the width of floor a person takes up, in meters. Same value as in person.js.
const GIRTH: f64 = 0.25;

/// How someone keeps their day. Mirrors the `habits` of `person` in person.js.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Habits {
  /// Middle of the bed they sleep in, as `(x, z)` in meters, with its head toward -z.
  /// After dark they are found there, asleep.
  pub bed: Option<(f64, f64)>,
  /// The hours of the day between which they are here at all, as `(from, to)`.
  pub hours: Option<(f64, f64)>,
  /// Their post, which decides what they talk about.
  pub trade: Option<&'static str>,
}

/// Someone who lives or works in the room. They stand, or sit on a seat of the height
/// given, at `(x, z)` in meters, facing `turn`, in radians (0 faces the door), and go to
/// bed at night if they have one. Others walk round them.
pub fn person(
  x: f64,
  z: f64,
  turn: f64,
  palette: Palette,
  seat: Option<f64>,
  habits: Habits,
) -> Item {
  let who = Person {
    x,
    z,
    turn,
    palette,
    seat,
    bed: habits.bed,
    hours: habits.hours,
    trade: habits.trade,
  };

  Item {
    collider: Some(Collider::new(x, z, GIRTH, GIRTH)),
    person: Some(who),
    ..Item::bare(Made::Person(who))
  }
}
