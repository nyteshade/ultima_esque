//! A town house: two storeys on a street.

use world::rng::Mulberry32;

use crate::number::real;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::materials::WallBuild;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::stair::{STAIR_WIDTH, STEP_GOING, Stair};
use super::super::stair_colliders::LANDING;
use super::super::standing_room::WALKER_RADIUS;
use super::super::wall_side::WallSide;

/// The least and greatest frontage of a town house, in metres. A medieval burgage plot
/// was a perch or a perch and a half wide (5 to 7.5 m); the browser version's town
/// houses, in `renderer/interiors/rooms/town.js`, are 7 to 10.5.
const FRONTAGE: (f64, f64) = (6.5, 8.0);

/// The least and greatest depth of a town house, in metres. (town.js: 6.5 to 8.5.)
const DEPTH: (f64, f64) = (7.5, 8.5);

/// Height of each storey, floor to floor, in metres: 2.7 below and 2.5 above, the upper
/// chamber being lower, as in surviving timber-framed houses.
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

/// Room left between a stair's landing and the wall beyond it, past a walker's own
/// radius, in metres: so the landing is somewhere to stand, not a squeeze.
const HEAD_SLACK: f64 = 0.3;

/// A town house, varied by `seed` in its frontage and depth: a living room below with
/// the hearth, a chamber above reached by a stair against the west wall. Stone walls
/// are built in a timber frame, as town houses were.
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
    &STOREYS,
    framed.house_wall(),
    &framed,
    roof,
    false,
  );

  plan.chimney_on(WallSide::East, 0.0);
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HOUSE,
  ));
  plan.stairs.push(side_stair(&plan, 0));
  plan.whole_storey(0, RoomUse::Living);
  plan.whole_storey(1, RoomUse::Bedroom);

  for storey in 0..STOREYS.len() {
    for side in WallSide::ALL {
      plan.house_windows(side, storey);
    }
  }

  plan
}
