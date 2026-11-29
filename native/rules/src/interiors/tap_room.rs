//! Who sits in an inn's tap room, and when. Mirrors the patrons of `inn` in
//! `renderer/interiors/rooms/inn.js`.

use crate::interiors::hours::within_hours;
use world::rng::Mulberry32;

/// How many patrons an inn seats of an evening. Same value as the five `seats` of `inn`
/// in inn.js.
pub const PATRONS: usize = 5;

/// The hours the one patron who sits here all day keeps, 0–24. Same values as in `inn`.
pub const ALL_DAY: (f64, f64) = (9.0, 1.0);

/// The earliest the others come in, how much later the latest does, and when they go
/// home, as hours of the day. Same values as in `inn`.
pub const EVENING_FROM: f64 = 16.0;
/// See [`EVENING_FROM`].
pub const EVENING_SPREAD: f64 = 3.0;
/// See [`EVENING_FROM`].
pub const HOME_BY: f64 = 0.5;

/// The slightest patron's build and how much stouter the stoutest is. Same values as in
/// `inn`.
pub const GIRTH_LEAST: f64 = 0.9;
/// See [`GIRTH_LEAST`].
pub const GIRTH_RANGE: f64 = 0.3;

/// One patron of a tap room: which of its seats they take, when they are there, and how
/// stout they are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patron {
  /// Their place in the room's list of seats.
  pub seat: usize,
  /// The hours between which they are here at all, 0–24.
  pub hours: (f64, f64),
  /// Their build, as a share of the usual: 0.9 to 1.2.
  pub girth: f64,
}

/// The patrons of a tap room with `seats` seats, drawn from `seed`: one who sits here all
/// day and the rest who come in when work is done and go home to bed, each on a seat of
/// their own. The same seed and the same seats always give the same patrons.
#[must_use]
pub fn patrons(seats: usize, seed: u32) -> Vec<Patron> {
  if seats == 0 {
    return Vec::new();
  }

  let mut rng = Mulberry32::new(seed);
  // One sits here all day: the seat the inn's own number picks, as `inn` picks it.
  let regular = usize::try_from(seed).map_or(0, |seed| seed % seats);
  let mut free: Vec<usize> = (0..seats).filter(|seat| *seat != regular).collect();
  let mut chosen = vec![regular];

  while chosen.len() < PATRONS.min(seats) && !free.is_empty() {
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      clippy::cast_precision_loss,
      reason = "a place in a short list"
    )]
    let at = (rng.next_f64() * free.len() as f64) as usize;
    let at = at.min(free.len() - 1);

    chosen.push(free.remove(at));
  }

  chosen
    .into_iter()
    .map(|seat| Patron {
      seat,
      hours: if seat == regular {
        ALL_DAY
      } else {
        (EVENING_FROM + rng.next_f64() * EVENING_SPREAD, HOME_BY)
      },
      girth: GIRTH_LEAST + GIRTH_RANGE * rng.next_f64(),
    })
    .collect()
}

/// Whether a patron keeping `hours` is in the tap room at `hour` of the day, 0–24.
#[must_use]
pub fn present(hour: f64, hours: (f64, f64)) -> bool {
  within_hours(hour, Some(hours))
}
