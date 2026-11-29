//! The guests at an inn's tables, through the screenshot's own setup: of an evening the
//! tap room is full of people seated at its benches and stools, and by day it is nearly
//! empty.

use super::meridian::meridian;
use super::tap_room_setup::{
  EVENING, MORNING, ON_THE_SEAT, Person, as_the_screenshot_draws, seats_and_tables, the_inn,
  the_landmark,
};

#[test]
fn the_screenshots_own_setup_seats_guests_in_the_inn_at_eight() {
  let (land, at, guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let (seats, _) = seats_and_tables(&stood);
  let in_the_room: Vec<Person> = guests
    .into_iter()
    .filter(|(at, _)| {
      seats
        .iter()
        .any(|(seat, _)| (seat[0] - at[0]).hypot(seat[2] - at[2]) <= ON_THE_SEAT)
    })
    .collect();

  assert_eq!(
    in_the_room.len(),
    5,
    "guests seated in the tap room at {EVENING}:00"
  );
}

#[test]
fn every_guest_sits_on_the_inns_own_floor_and_not_under_it() {
  let (land, at, guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let game::Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  let (seats, _) = seats_and_tables(&stood);
  let floor = stood.y + plan.floor_level(0);
  let seated: Vec<[f64; 3]> = guests
    .into_iter()
    .map(|(at, _)| at)
    .filter(|at| {
      seats
        .iter()
        .any(|(seat, _)| (seat[0] - at[0]).hypot(seat[2] - at[2]) <= ON_THE_SEAT)
    })
    .collect();

  assert_eq!(seated.len(), 5, "guests seated in the tap room");

  for (index, at) in seated.iter().enumerate() {
    // A sitter's soles are on the floor, less the drop into the seat: never under it.
    assert!(
      at[1] > floor - 0.5 && at[1] < floor + 1.0,
      "guest {index} sits at {:.2} m, the inn's floor at {floor:.2} m",
      at[1]
    );
  }
}

#[test]
fn the_innkeeper_keeps_the_bar_at_eight_in_the_evening() {
  let (land, at, guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let game::Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  let floor = stood.y + plan.floor_level(0);
  let tile = meridian().manifest.tile_size_meters;
  // The bar's post, where the innkeeper stands: the counter's own marked point, which is
  // behind the bar and clear of the stools a guest sits on.
  let post = land
    .markers_near(stood.x / tile, stood.z / tile, 30.0)
    .expect("the inn's marked points")
    .into_iter()
    .find(|marker| {
      marker.landmark == the_landmark(&land, &stood)
        && marker.kind == models::MarkerKind::Post
        && (marker.at[0] - stood.x).hypot(marker.at[2] - stood.z) < 12.0
    })
    .expect("the inn has a post");
  let keeper = guests.iter().find(|(at, _)| {
    (at[0] - post.at[0]).hypot(at[2] - post.at[2]) <= 0.5
      && at[1] > floor - 0.5
      && at[1] < floor + 2.0
  });

  assert!(
    keeper.is_some(),
    "nobody behind the bar at {EVENING}:00, whose post is at {:.1},{:.1}",
    post.at[0],
    post.at[2]
  );
}

#[test]
fn the_screenshots_own_setup_leaves_the_tap_room_nearly_empty_by_day() {
  let (land, at, guests) = as_the_screenshot_draws(MORNING);
  let stood = the_inn(&land, at);
  let (seats, _) = seats_and_tables(&stood);
  let in_the_room = guests
    .iter()
    .filter(|(at, _)| {
      seats
        .iter()
        .any(|(seat, _)| (seat[0] - at[0]).hypot(seat[2] - at[2]) <= ON_THE_SEAT)
    })
    .count();

  assert!(
    in_the_room <= 1,
    "guests seated in the tap room at {MORNING}:00: {in_the_room}"
  );
}
