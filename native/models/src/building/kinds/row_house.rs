//! A row house: a town house built for a continuous row on a burgage plot.

use world::rng::Mulberry32;

use crate::number::real;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::chimney::{CHIMNEY_SIDE, Chimney};
use super::super::door::DoorSize;
use super::super::materials::WallBuild;
use super::super::opening::{Opening, WallRef};
use super::super::partition::{Axis, PARTITION_THICKNESS};
use super::super::room::RoomUse;
use super::super::stair::{STAIR_WIDTH, STEP_GOING, Stair};
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::draft::HEARTH_WIDTH;
use super::garret::garret_wall;
use super::town_house::{side_ladder, side_stair};

/// The least and greatest frontage of a row house, in metres. A medieval burgage plot
/// was laid out a perch wide (16.5 feet, 5.03 m), and the houses that fill such plots
/// from party wall to party wall are 5 to 6 m across.
const FRONTAGE: (f64, f64) = (5.0, 6.0);

/// The least and greatest depth of a row house, in metres: two rooms deep, 10.5 to 12 m,
/// as the surviving houses on burgage plots are (the plot itself runs back 30 m or more
/// as a yard).
const DEPTH: (f64, f64) = (10.5, 12.0);

/// Height of the ground storey and of each chamber storey, floor to floor, in metres:
/// the same as a town house's.
const STOREYS: (f64, f64) = (2.7, 2.5);

/// Of every four row houses, how many have a second storey of chambers under the garret.
const TALL_IN_FOUR: f64 = 1.0;

/// How much of a back bedroom's width the bed beside a dog-leg stair needs, in metres:
/// a single bed 0.95 m wide, 0.15 m at the wall to tuck its blanket in, and a walker's
/// 0.84 m way past it with a 0.1 m step of the grid a floor is walked on to spare.
const BED_BESIDE_STAIRS: f64 = 2.04;

/// The narrowest a row house may be inside, across its frontage, in metres, for a
/// second storey of chambers reached by a dog-leg: the two flights side by side, the
/// spine wall between them and the bed beside them. A house narrower than that has one
/// storey of chambers under its garret.
const DOG_LEG_FROM: f64 = 2.0 * STAIR_WIDTH + PARTITION_THICKNESS + BED_BESIDE_STAIRS;

/// Depth of the back room, in metres from the back wall's inside face to the middle of
/// the cross wall: the landing at the stair's head (1.3 m), its 3.75 m flight, and at
/// its foot a landing and the swing of the door from the front room (1.85 m).
const BACK_ROOM: f64 = 6.9;

/// How far the middle of a door stands from a party wall's inside face, in metres:
/// half its doorway and a pier.
const DOOR_FROM_WALL: f64 = 0.8;

/// How far from the east wall's inside face the middle of the chimney stands on the
/// cross wall, in metres: half the hearths that stand back to back under it and a
/// hand's breadth, leaving the door by the stair at the wall's other end.
const STACK_FROM_EAST: f64 = HEARTH_WIDTH / 2.0 + 0.3;

/// Width and height of the shop window, in metres: the wide unglazed-looking opening a
/// medieval shop sold through, its sill at counter height.
const SHOP_WINDOW: (f64, f64) = (1.6, 1.2);

/// A row house, varied by `seed` in its frontage and depth, which side its door is on,
/// whether its front room is a shop or a hall, and whether it has one storey of chambers
/// or two under the garret. Its side walls are party walls with no opening in them; the
/// front door and the shop or hall window face the street, a back door opens on the
/// yard, the hearths of the two ground-floor rooms stand back to back under one stack,
/// and the roof's gable is turned to the street, as on a narrow plot it must be.
#[must_use]
pub(in super::super) fn row_house(seed: u32, style: &BuildingStyle) -> BuildingPlan {
  let mut rng = Mulberry32::new(seed);
  let width = FRONTAGE.0 + (FRONTAGE.1 - FRONTAGE.0) * rng.next_f64();
  let depth = DEPTH.0 + (DEPTH.1 - DEPTH.0) * rng.next_f64();
  let door_side = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
  let is_shop = rng.next_f64() < 0.5;
  let tall = rng.next_f64() * 4.0 < TALL_IN_FOUR;
  let framed = BuildingStyle {
    build: if style.build == WallBuild::Stone {
      WallBuild::Framed
    } else {
      style.build
    },
    ..*style
  };
  let chambers = if tall && width - 2.0 * framed.house_wall() >= DOG_LEG_FROM {
    2
  } else {
    1
  };
  let mut storeys = vec![STOREYS.0];

  storeys.extend(std::iter::repeat_n(STOREYS.1, chambers));
  let roof = framed.roof_over(width, depth);

  storeys.push(garret_wall(&roof));

  let mut plan = BuildingPlan::rect(
    BuildingKind::RowHouse,
    (width, depth),
    &storeys,
    framed.house_wall(),
    &framed,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let wall_z = north + BACK_ROOM;
  let garret = storeys.len() - 1;
  plan.chimney = Some(Chimney {
    x: east - STACK_FROM_EAST,
    z: wall_z,
    side: CHIMNEY_SIDE,
    top: plan.stack_top(),
  });

  let front = WallRef::Outer(WallSide::South);
  let back = WallRef::Outer(WallSide::North);
  let door_x = door_side * (east - DOOR_FROM_WALL);

  plan.try_opening(Opening::door(front, 0, door_x, DoorSize::HOUSE));
  plan.try_opening(Opening::door(
    back,
    0,
    east - DOOR_FROM_WALL - 0.4,
    DoorSize::HOUSE,
  ));

  for storey in 0..garret {
    let wall = plan.inside_wall(storey, Axis::AlongX, wall_z, (west, east));

    plan.try_opening(Opening::door(
      WallRef::Partition(wall),
      storey,
      west + DOOR_FROM_WALL,
      DoorSize::HOUSE,
    ));
    // The last climb, to the garret, is a ladder: a house this narrow has no room for
    // another flight under its roof.
    let stair = if storey + 1 == garret {
      side_ladder(&plan, storey)
    } else if storey == 0 {
      side_stair(&plan, storey)
    } else {
      // A second full flight doubles back beside the first, a dog-leg along the same
      // party wall, and leaves the rest of the back room a chamber. A spine wall
      // stands between the two flights, the length of the upper one, as in a boxed
      // stair: the upper flight is walled on that side and railed on the other, and
      // stands its own thickness clear of the hole the lower one comes up through.
      let Stair::Straight { foot_z, .. } = side_stair(&plan, storey) else {
        continue;
      };
      let (steps, _) = plan.steps_of(storey);
      let upper_foot = foot_z - real(steps) * STEP_GOING;

      plan.inside_wall(
        storey,
        Axis::AlongZ,
        west + STAIR_WIDTH + HALF_WALL,
        (upper_foot, foot_z),
      );

      Stair::Straight {
        from_storey: storey,
        foot_x: west + STAIR_WIDTH * 1.5 + PARTITION_THICKNESS,
        foot_z: upper_foot,
        toward: WallSide::South,
      }
    };

    plan.stairs.push(stair);
    plan.room(
      storey,
      (west, east, wall_z + HALF_WALL, south),
      match (storey, is_shop) {
        (0, true) => RoomUse::Shop,
        (0, false) => RoomUse::Living,
        _ => RoomUse::Chamber,
      },
    );
    plan.room(
      storey,
      (west, east, north, wall_z - HALF_WALL),
      if storey == 0 {
        RoomUse::Kitchen
      } else {
        RoomUse::Bedroom
      },
    );
  }

  plan.garret(garret, RoomUse::Garret);

  // The street front: the shop's wide window, or the hall's, beside the door.
  let window_x = -door_side * (east - 0.3 - SHOP_WINDOW.0 / 2.0);

  if is_shop {
    plan.try_opening(Opening::tall_window(
      front,
      0,
      window_x,
      SHOP_WINDOW,
      super::super::opening::WINDOW_SILL,
    ));
  } else {
    plan.try_opening(Opening::window(front, 0, window_x, true, true));
  }

  plan.house_windows(WallSide::North, 0);

  for storey in 1..garret {
    plan.house_windows(WallSide::South, storey);
    plan.house_windows(WallSide::North, storey);
  }

  plan
}
