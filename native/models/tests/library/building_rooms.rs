//! The rooms of every kind of building, over seeds and climates: every floor is divided
//! into rooms, every room is furnished as rooms of its use are, and what stands in a
//! room stands where such a thing does.

use models::{
  Axis, BuildingKind, BuildingPlan, PARTITION_THICKNESS, Piece, Placed, Room, RoomUse, Stairwell,
};

use crate::building_plans::every_plan;

/// Spacing of the points a floor is sampled at, in metres.
const SAMPLE: f64 = 0.25;

/// How far inside a storey's corner the first sample is, in metres: a figure no wall
/// is set out at, so no sample lies exactly on a room's edge.
const OFFSET: f64 = 0.1037;

/// The pieces of a plan that stand in a room.
fn pieces_in<'a>(plan: &'a BuildingPlan, room: &'a Room) -> impl Iterator<Item = &'a Placed> {
  plan
    .furniture
    .iter()
    .filter(move |placed| placed.storey == room.storey && room.holds(placed.x, placed.z))
}

/// True for a bed of any kind.
fn is_bed(piece: &Piece) -> bool {
  matches!(
    piece,
    Piece::Bed { .. }
      | Piece::DoubleBed { .. }
      | Piece::BunkBed { .. }
      | Piece::BoxBed { .. }
      | Piece::Pallet { .. }
  )
}

#[test]
fn every_storeys_floor_belongs_to_a_room_and_no_two_rooms_share_any() {
  let (mut points, mut storeys) = (0, 0);

  for (name, plan) in every_plan() {
    for storey in 0..plan.storeys.len() {
      let (west, east, north, south) = plan.interior(storey);
      let rooms: Vec<&Room> = plan
        .rooms
        .iter()
        .filter(|room| room.storey == storey)
        .collect();
      let inside = plan.storey_radius(storey) - plan.wall_thickness;
      let mut x = west + OFFSET;

      assert!(!rooms.is_empty(), "{name}: storey {storey} has no room");

      while x < east {
        let mut z = north + OFFSET;

        while z < south {
          let on_the_floor = !plan.footprint.is_round() || x.hypot(z) < inside;
          let held = rooms.iter().filter(|room| room.holds(x, z)).count();
          let in_a_wall = plan.partitions.iter().any(|wall| {
            let (across, along) = match wall.axis {
              Axis::AlongX => (z - wall.at, x),
              Axis::AlongZ => (x - wall.at, z),
            };

            // A stair may climb through the line of a wall that stops at its flank.
            let on_a_stair = plan.stairwells().iter().any(|well| match *well {
              Stairwell::Rect {
                storey: holed,
                west,
                east,
                north,
                south,
              } => {
                (holed == storey || holed == storey + 1)
                  && x >= west
                  && x <= east
                  && z >= north
                  && z <= south
              }
              Stairwell::Sector { .. } => false,
            });

            wall.storey == storey
              && across.abs() <= PARTITION_THICKNESS / 2.0 + 1e-9
              && (on_a_stair
                || (along >= wall.from - PARTITION_THICKNESS
                  && along <= wall.to + PARTITION_THICKNESS))
          });

          if on_the_floor {
            assert!(
              held == 1 || (held == 0 && in_a_wall),
              "{name}: {held} rooms hold {x:.2},{z:.2} on storey {storey}"
            );
            points += 1;
          }

          z += SAMPLE;
        }

        x += SAMPLE;
      }

      storeys += 1;
    }
  }

  assert!(
    storeys >= BuildingKind::ALL.len() * 7 * 6,
    "{storeys} storeys"
  );
  assert!(
    points > 1_000_000,
    "only {points} points of floor were tried"
  );
}

#[test]
fn every_room_is_furnished_as_fully_as_rooms_of_its_use_are() {
  let mut rooms = 0;
  let mut wrong = Vec::new();

  for (name, plan) in every_plan() {
    for room in &plan.rooms {
      let (least, most) = room.purpose.furnished_share();
      let share = plan.furnished_share(room);

      if !(least..=most).contains(&share) {
        wrong.push(format!(
          "{name}: the {:?} on storey {} ({:.1} by {:.1} m) has {share:.3} of its floor under \
           furniture, outside {least} to {most}",
          room.purpose,
          room.storey,
          room.width(),
          room.depth()
        ));
      }

      rooms += 1;
    }
  }

  assert!(
    wrong.is_empty(),
    "{} rooms, such as:\n{}",
    wrong.len(),
    wrong
      .iter()
      .take(12)
      .cloned()
      .collect::<Vec<_>>()
      .join("\n")
  );
  assert!(rooms > 3_000, "only {rooms} rooms were measured");
}

#[test]
fn an_inn_has_a_bar_a_kitchen_and_guest_rooms_each_with_a_bed() {
  let mut inns = 0;

  for (name, plan) in every_plan() {
    if plan.kind != BuildingKind::Inn {
      continue;
    }

    let has = |room: &Room, wanted: &dyn Fn(&Piece) -> bool| {
      pieces_in(&plan, room).any(|placed| wanted(&placed.piece))
    };
    let of = |purpose: RoomUse| {
      plan
        .rooms
        .iter()
        .filter(move |room| room.purpose == purpose)
    };
    let guest_rooms: Vec<&Room> = of(RoomUse::Bedroom).collect();

    // Four guest rooms is the least a house that lives by lodging keeps.
    assert!(
      guest_rooms.len() >= 4,
      "{name}: {} guest rooms",
      guest_rooms.len()
    );

    for room in guest_rooms {
      assert!(room.storey > 0, "{name}: a guest room on the ground floor");
      assert!(has(room, &is_bed), "{name}: a guest room without a bed");
      assert!(
        has(room, &|piece| matches!(
          piece,
          Piece::Chest | Piece::Washstand
        )),
        "{name}: a guest room with nowhere to put anything"
      );
    }

    for room in of(RoomUse::Chamber) {
      assert!(
        has(room, &|piece| matches!(piece, Piece::DoubleBed { .. })),
        "{name}: the innkeeper's room without its bed"
      );
    }

    for room in of(RoomUse::TapRoom) {
      let tables = pieces_in(&plan, room)
        .filter(|placed| matches!(placed.piece, Piece::Table { .. }))
        .count();

      assert!(
        has(room, &|piece| matches!(piece, Piece::BarCounter { .. })),
        "{name}: a tap room without a bar"
      );
      assert!(
        has(room, &|piece| matches!(piece, Piece::CaskStillage)),
        "{name}: a bar without a cask"
      );
      assert!(tables >= 3, "{name}: only {tables} tables in the tap room");

      // A seat is 0.55 m of bench or settle, or a stool.
      let seats: f64 = pieces_in(&plan, room)
        .map(|placed| match placed.piece {
          Piece::Bench { width } | Piece::Settle { width } => (width / 0.55).floor(),
          Piece::Stool | Piece::Chair => 1.0,
          _ => 0.0,
        })
        .sum();

      assert!(seats >= 24.0, "{name}: the tap room seats only {seats}");
    }

    assert_eq!(
      of(RoomUse::Chamber).count(),
      1,
      "{name}: the innkeeper's room"
    );
    assert_eq!(of(RoomUse::Kitchen).count(), 1, "{name}: the kitchen");
    assert_eq!(of(RoomUse::Garret).count(), 1, "{name}: the garret");
    inns += 1;
  }

  assert_eq!(inns, 7 * 6, "inns looked into");
}
