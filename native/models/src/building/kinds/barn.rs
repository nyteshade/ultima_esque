//! A threshing barn.

use world::rng::Mulberry32;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;

/// The least and greatest length of a barn, in metres. An English threshing barn has
/// three to five bays of 4 to 5 m: 14 to 20 m over the walls.
const LENGTH: (f64, f64) = (14.0, 20.0);

/// The least and greatest width of a barn, in metres: one span of tie beam, 7 to 9 m.
const WIDTH: (f64, f64) = (7.0, 9.0);

/// Height of the walls, floor to eaves, in metres: 4.4, so a cart loaded 3 m high comes
/// in under the 3.2 m leaves of the cart doors and the plate over them.
const HEIGHT: f64 = 4.4;

/// Height of the slits' sills above the floor, in metres: over the top of the hay and
/// the sheaves stacked against the walls, where the air must pass.
const SLIT_SILL: f64 = 2.4;

/// How far apart the ventilation slits stand along the walls, in metres: one to a bay.
const SLIT_SPACING: f64 = 4.0;

/// How near the cart doors a slit may stand, in metres from the middle of the wall:
/// clear of the doorway (3.2 m wide) and its posts.
const SLITS_FROM: f64 = 3.0;

/// A threshing barn, varied by `seed` in its length and width: one great room, tall cart
/// doors in the middle of both long sides with the threshing floor between them (the
/// through draught winnowed the grain), bays for sheaves and hay to either end, and
/// narrow slits for air.
#[must_use]
pub(in super::super) fn barn(seed: u32, style: &BuildingStyle) -> BuildingPlan {
  let mut rng = Mulberry32::new(seed);
  let length = LENGTH.0 + (LENGTH.1 - LENGTH.0) * rng.next_f64();
  let width = WIDTH.0 + (WIDTH.1 - WIDTH.0) * rng.next_f64();
  let roof = style.roof_over(length, width);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Barn,
    (length, width),
    &[HEIGHT],
    style.house_wall(),
    style,
    roof,
    false,
  );

  for side in [WallSide::South, WallSide::North] {
    plan.try_opening(Opening::door(WallRef::Outer(side), 0, 0.0, DoorSize::GATE));
  }

  plan.whole_storey(0, RoomUse::Barn);

  for side in [WallSide::South, WallSide::North] {
    let mut along = SLITS_FROM;

    while along < length / 2.0 {
      for end in [-1.0, 1.0] {
        plan.try_opening(Opening {
          sill: SLIT_SILL,
          ..Opening::slit(WallRef::Outer(side), 0, end * along)
        });
      }

      along += SLIT_SPACING;
    }
  }

  for side in [WallSide::East, WallSide::West] {
    plan.try_opening(Opening {
      sill: SLIT_SILL,
      ..Opening::slit(WallRef::Outer(side), 0, 0.0)
    });
  }

  plan
}
