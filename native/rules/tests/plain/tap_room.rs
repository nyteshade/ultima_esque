//! Who sits in an inn's tap room, and when: one patron all day, the rest of an evening,
//! each on a seat of their own.

use rules::interiors::tap_room::{
  ALL_DAY, EVENING_FROM, HOME_BY, PATRONS, Patron, patrons, present,
};

/// The seats a tap room of the inn's size has at its tables.
const SEATS: usize = 9;

/// The inns tried: enough that every seat comes up as the one who sits all day.
const INNS: u32 = 40;

/// The hour of the evening the tap room is full, 0–24.
const EVENING: f64 = 20.0;

/// The hour of the morning only the one who sits all day is there, 0–24.
const MORNING: f64 = 10.0;

#[test]
fn an_inn_seats_five_patrons_each_on_a_seat_of_their_own() {
  for seed in 0..INNS {
    let drawn = patrons(SEATS, seed);

    assert_eq!(drawn.len(), PATRONS, "inn {seed}");

    let mut seats: Vec<usize> = drawn.iter().map(|patron| patron.seat).collect();

    seats.sort_unstable();
    seats.dedup();
    assert_eq!(seats.len(), PATRONS, "inn {seed} seats two on one seat");

    for patron in &drawn {
      assert!(
        patron.seat < SEATS,
        "inn {seed} seats a patron off the room"
      );
      assert!(
        (0.9..=1.2).contains(&patron.girth),
        "inn {seed} gives a build of {}",
        patron.girth
      );
    }
  }
}

#[test]
fn one_patron_sits_here_all_day_and_the_rest_come_in_of_an_evening() {
  for seed in 0..INNS {
    let drawn = patrons(SEATS, seed);
    let all_day: Vec<&Patron> = drawn
      .iter()
      .filter(|patron| patron.hours == ALL_DAY)
      .collect();

    assert_eq!(all_day.len(), 1, "inn {seed}");

    for patron in drawn.iter().filter(|patron| patron.hours != ALL_DAY) {
      assert!(
        patron.hours.0 >= EVENING_FROM && patron.hours.0 < EVENING_FROM + 3.0,
        "inn {seed} brings a patron in at {}",
        patron.hours.0
      );
      assert_eq!(patron.hours.1, HOME_BY, "inn {seed}");
    }
  }
}

#[test]
fn the_tap_room_is_full_of_an_evening_and_nearly_empty_by_day() {
  for seed in 0..INNS {
    let drawn = patrons(SEATS, seed);
    let evening = drawn
      .iter()
      .filter(|patron| present(EVENING, patron.hours))
      .count();
    let morning = drawn
      .iter()
      .filter(|patron| present(MORNING, patron.hours))
      .count();

    assert_eq!(evening, PATRONS, "inn {seed} at {EVENING}:00");
    assert_eq!(morning, 1, "inn {seed} at {MORNING}:00");
  }
}

#[test]
fn a_tap_room_with_no_seat_seats_nobody() {
  assert!(patrons(0, 7).is_empty());
}
