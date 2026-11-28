//! A town house: two storeys on a street.

use world::rng::Mulberry32;

use crate::number::real;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::chimney::{CHIMNEY_SIDE, Chimney};
use super::super::door::DoorSize;
use super::super::materials::WallBuild;
use super::super::opening::{Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::stair::{LADDER_GOING, STAIR_WIDTH, STEP_GOING, Stair};
use super::super::stair_colliders::LANDING;
use super::super::standing_room::WALKER_RADIUS;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::garret::garret_wall;

/// The least and greatest frontage of a town house, in metres. A medieval burgage plot
/// was a perch or a perch and a half wide (5 to 7.5 m); the browser version's town
/// houses, in `renderer/interiors/rooms/town.js`, are 7 to 10.5.
const FRONTAGE: (f64, f64) = (6.5, 8.0);

/// The least and greatest depth of a town house, in metres. (town.js: 6.5 to 8.5.)
const DEPTH: (f64, f64) = (7.5, 8.5);

/// Height of the two full storeys, floor to floor, in metres: 2.7 below and 2.5 above,
/// the upper chambers being lower, as in surviving timber-framed houses.
const STOREYS: [f64; 2] = [2.7, 2.5];

/// The straight stair every building of more than one storey here has: against a side
/// wall, climbing north, its head a landing short of the back wall. Flights from even
/// storeys run up the west wall and from odd ones up the east, so no flight starts in
/// the hole the one below comes up through.
pub(in super::super) fn side_stair(plan: &BuildingPlan, from_storey: usize) -> Stair {
  let (west, east, north, _) = plan.interior(from_storey);
  let (steps, _) = plan.steps_of(from_storey);
  let head = north + LANDING + WALKER_RADIUS + HEAD_SLACK;
  let foot_x = if from_storey.is_multiple_of(2) {
    west + STAIR_WIDTH / 2.0
  } else {
    east - STAIR_WIDTH / 2.0
  };

  Stair::Straight {
    from_storey,
    foot_x,
    foot_z: head + real(steps) * STEP_GOING,
    toward: WallSide::North,
  }
}

/// The ladder to a garret, where a house is too narrow for a second flight: against a
/// side wall like [`side_stair`], on the side that rule gives its storey, climbing north
/// to a trap a landing short of the back wall.
pub(in super::super) fn side_ladder(plan: &BuildingPlan, from_storey: usize) -> Stair {
  let (west, east, north, _) = plan.interior(from_storey);
  let head = north + LANDING + WALKER_RADIUS + HEAD_SLACK;
  let foot_x = if from_storey.is_multiple_of(2) {
    west + STAIR_WIDTH / 2.0
  } else {
    east - STAIR_WIDTH / 2.0
  };

  Stair::Ladder {
    from_storey,
    foot_x,
    foot_z: head + LADDER_GOING,
    toward: WallSide::North,
  }
}

/// Room left between a stair's landing and the wall beyond it, past a walker's own
/// radius, in metres: so the landing is somewhere to stand, not a squeeze.
const HEAD_SLACK: f64 = 0.3;

/// Depth of the kitchen, in metres from the back wall's inside face to the middle of
/// the wall between it and the hall: room for the cooking hearth, a work table and the
/// way to the back door.
const KITCHEN: f64 = 2.9;

/// How far from the east wall's inside face the middle of the chimney stands, in metres:
/// the garret stair, and half the hearths that stand back to back under it.
const STACK_FROM_EAST: f64 = 2.1;

/// How far the middle of the door between hall and kitchen stands from the end of the
/// wall it is in, in metres: half its doorway and a post.
const DOOR_FROM_END: f64 = 0.8;

/// A town house, varied by `seed` in its frontage and depth: the hall on the street and
/// the kitchen behind it, their hearths back to back under one stack; two chambers
/// above; a garret under the roof. A stair against the west wall climbs from the hall,
/// and one against the east wall from the front chamber to the garret. Stone walls are
/// built in a timber frame, as town houses were.
#[must_use]
pub(in super::super) fn town_house(seed: u32, style: &BuildingStyle) -> BuildingPlan {
  let mut rng = Mulberry32::new(seed);
  let width = FRONTAGE.0 + (FRONTAGE.1 - FRONTAGE.0) * rng.next_f64();
  let depth = DEPTH.0 + (DEPTH.1 - DEPTH.0) * rng.next_f64();
  let framed = BuildingStyle {
    build: if style.build == WallBuild::Stone {
      WallBuild::Framed
    } else {
      style.build
    },
    ..*style
  };
  let roof = framed.roof_over(width, depth);
  let mut plan = BuildingPlan::rect(
    BuildingKind::TownHouse,
    (width, depth),
    &[STOREYS[0], STOREYS[1], garret_wall(&roof)],
    framed.house_wall(),
    &framed,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let wall_z = north + KITCHEN;

  plan.chimney = Some(Chimney {
    x: east - STACK_FROM_EAST,
    z: wall_z,
    side: CHIMNEY_SIDE,
    top: plan.stack_top(),
  });
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HOUSE,
  ));
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::North),
    0,
    east - STACK_FROM_EAST - 0.2,
    DoorSize::HOUSE,
  ));

  // The cross wall stops at the flank of each stair, which climbs through it.
  for (storey, ends, door_x) in [
    (
      0,
      (west + STAIR_WIDTH, east),
      west + STAIR_WIDTH + DOOR_FROM_END,
    ),
    (
      1,
      (west + STAIR_WIDTH, east - STAIR_WIDTH),
      west + STAIR_WIDTH + DOOR_FROM_END,
    ),
  ] {
    let wall = plan.inside_wall(storey, Axis::AlongX, wall_z, ends);

    plan.try_opening(Opening::door(
      WallRef::Partition(wall),
      storey,
      door_x,
      DoorSize::INNER,
    ));
    plan.stairs.push(side_stair(&plan, storey));
  }

  plan.room(0, (west, east, wall_z + HALF_WALL, south), RoomUse::Living);
  plan.room(0, (west, east, north, wall_z - HALF_WALL), RoomUse::Kitchen);
  plan.room(1, (west, east, wall_z + HALF_WALL, south), RoomUse::Chamber);
  plan.room(1, (west, east, north, wall_z - HALF_WALL), RoomUse::Bedroom);

  for storey in 0..2 {
    for side in WallSide::ALL {
      plan.house_windows(side, storey);
    }
  }

  plan.garret(2, RoomUse::Garret);
  plan
}
