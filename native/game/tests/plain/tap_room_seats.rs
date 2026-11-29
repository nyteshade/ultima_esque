//! Where the guests at an inn's tables sit: each on a seat of their own, facing their
//! table, on the inn's own floor, and clear of the walls, the tables and one another.

use game::LifeMoment;
use models::{Piece, RoomUse, Vec3};
use render::LivingPose;
use rules::water_surface::Sea;
use world::WorldSampler;

use super::meridian::meridian;
use super::tap_room_setup::{
  EVENING, FACING, GIRTH, ON_THE_SEAT, Person, STEP, as_the_screenshot_draws, seats_and_tables,
  the_inn,
};

#[test]
fn every_guest_sits_on_a_seat_of_their_own_facing_their_table() {
  let (land, at, guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let (seats, tables) = seats_and_tables(&stood);

  assert!(!seats.is_empty(), "the tap room has no seat at a table");

  for (index, (at, turn)) in guests.iter().enumerate() {
    let (away, seat) = seats
      .iter()
      .map(|(seat, seat_turn)| {
        (
          (seat[0] - at[0]).hypot(seat[2] - at[2]),
          (*seat, *seat_turn),
        )
      })
      .min_by(|a, b| a.0.total_cmp(&b.0))
      .expect("a seat");

    if away > ON_THE_SEAT {
      // Not a guest of this inn: the townsfolk walk the streets outside it.
      continue;
    }

    for (other, (elsewhere, _)) in guests.iter().enumerate() {
      if other != index {
        assert!(
          (elsewhere[0] - seat.0[0]).hypot(elsewhere[2] - seat.0[2]) > ON_THE_SEAT,
          "guests {index} and {other} share a seat"
        );
      }
    }

    let off = (turn - seat.1).rem_euclid(std::f64::consts::TAU);
    let off = off.min(std::f64::consts::TAU - off);

    assert!(
      off <= FACING,
      "guest {index} faces {off:.2} rad off the seat"
    );
    assert!(
      tables
        .iter()
        .any(|table| (table[0] - at[0]).hypot(table[2] - at[2]) <= 1.6),
      "guest {index} has no table by them"
    );
  }
}

#[test]
fn no_guest_stands_in_a_wall_a_table_or_another_person() {
  let (land, at, guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let game::Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  let room = plan
    .rooms
    .iter()
    .find(|room| room.storey == 0 && room.purpose == RoomUse::TapRoom)
    .expect("the inn has a tap room");
  let (seats, _) = seats_and_tables(&stood);
  let seated: Vec<Person> = guests
    .into_iter()
    .filter(|(at, _)| {
      seats
        .iter()
        .any(|(seat, _)| (seat[0] - at[0]).hypot(seat[2] - at[2]) <= ON_THE_SEAT)
    })
    .collect();
  let local = |at: [f64; 3]| {
    (Vec3::new(at[0], 0.0, at[2]) - Vec3::new(stood.x, 0.0, stood.z)).turned_y(-stood.turn)
  };

  for (index, (at, _)) in seated.iter().enumerate() {
    let here = local(*at);

    assert!(
      (room.west + GIRTH..=room.east - GIRTH).contains(&here.x)
        && (room.north + GIRTH..=room.south - GIRTH).contains(&here.z),
      "guest {index} stands in a wall"
    );

    for (other, (elsewhere, _)) in seated.iter().enumerate() {
      if other != index {
        assert!(
          (elsewhere[0] - at[0]).hypot(elsewhere[2] - at[2]) > 2.0 * GIRTH,
          "guests {index} and {other} overlap"
        );
      }
    }

    // A sitter's knees go under the table, so their middle may be a girth from its edge;
    // what must not happen is their middle being inside the table itself.
    for placed in &plan.furniture {
      if placed.storey != 0
        || !matches!(
          placed.piece,
          Piece::Table { .. } | Piece::LongTable { .. } | Piece::HighTable { .. }
        )
      {
        continue;
      }

      let extent = placed.piece.extent();
      let turned = Vec3::new(here.x - placed.x, 0.0, here.z - placed.z).turned_y(-placed.turn);

      assert!(
        turned.x.abs() > extent.half_width || turned.z.abs() > extent.half_depth,
        "guest {index} stands inside a table"
      );
    }
  }
}

#[test]
fn a_guest_sits_rather_than_stands() {
  let (land, at, _) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let (seats, _) = seats_and_tables(&stood);
  let world = meridian();
  let sampler = WorldSampler::new(&world).expect("the world's grids");
  let mut guests = game::TapRoomLife::new();
  let mut gaits = game::FigureGaits::new();
  let mut living = Vec::new();
  let manifest = &world.manifest;
  let moment = LifeMoment {
    dt: STEP,
    seconds: 0.0,
    hour: EVENING,
    day: 0.0,
    abed: 0.0,
    lamp: 0.0,
    fall: 0.0,
    wind: 0.0,
    birds_out: 0.0,
    freezing: false,
    terrain: "grass".to_owned(),
    underwater: false,
    coast: 0.0,
    avatar: [
      stood.x / manifest.tile_size_meters,
      stood.z / manifest.tile_size_meters,
      0.0,
    ],
    walked: false,
    indoors: false,
    camera: [stood.x, stood.y + 1.6, stood.z],
    sea: Sea::of(manifest, 0.0, 0.0),
  };

  // The inn's marked points, as the chunk builder's threads work them out for a frame.
  let tile = manifest.tile_size_meters;

  land
    .markers_near(stood.x / tile, stood.z / tile, 60.0)
    .expect("the inn's marked points");
  guests.step(
    (manifest, &sampler),
    &land,
    &moment,
    &mut gaits,
    &mut living,
  );

  assert!(!living.is_empty(), "nobody in the tap room");
  assert!(!seats.is_empty(), "the tap room has no seat at a table");

  for thing in &living {
    let LivingPose::Figure(pose) = &thing.pose else {
      panic!("a guest is not a figure");
    };
    // Seated, the hips drop into the seat: a standing figure's legs hang straight.
    let thigh = pose.legs[0][0];

    assert!(
      thigh.abs() > 0.5,
      "a guest is not seated: the thigh swings {thigh:.2} rad"
    );
  }
}
