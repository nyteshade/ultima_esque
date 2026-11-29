//! `--inside KIND`: where a room of the nearest building of a kind is.

use models::{BuildingKind, BuildingPlan, Placed, Room, Vec3};

use crate::game_error::GameError;
use crate::land::{Land, Subject};

/// How far from `--at` a building of the kind asked for is looked for, in meters: a few
/// kilometers, past the next town in any direction on Meridian, whose landmarks are a
/// kilometer or two apart.
const SEARCH_REACH: f64 = 4000.0;

/// How far apart the points of a room's floor are tried, in meters: a hand's breadth,
/// fine enough to find the gap between a table and a wall.
const SPOT_STEP: f64 = 0.1;

/// How much clear floor a spot must have in every direction to be worth standing on, in
/// meters: the avatar's own radius and a little, so that its feet are not in a barrel.
const CLEAR_ENOUGH: f64 = 0.45;

/// How far a point is from a piece of furniture's footprint, in meters: zero inside it.
fn away_from(placed: &Placed, x: f64, z: f64) -> f64 {
  let extent = placed.piece.extent();
  // The point in the piece's own frame, where its footprint is a rectangle about zero.
  let local = Vec3::new(x - placed.x, 0.0, z - placed.z).turned_y(-placed.turn);
  let across = (local.x.abs() - extent.half_width).max(0.0);
  let along = (local.z.abs() - extent.half_depth).max(0.0);

  across.hypot(along)
}

/// How much clear floor a point of `room` has in every direction, in meters: the least of
/// its distances to the room's four walls and to every piece of furniture standing on the
/// room's floor.
fn clearance(plan: &BuildingPlan, room: &Room, x: f64, z: f64) -> f64 {
  let walls = (x - room.west)
    .min(room.east - x)
    .min(z - room.north)
    .min(room.south - z);
  let furniture = plan
    .furniture
    .iter()
    .filter(|placed| placed.storey == room.storey && room.holds(placed.x, placed.z))
    .map(|placed| away_from(placed, x, z))
    .fold(f64::MAX, f64::min);

  walls.min(furniture)
}

/// The clearest point of `room`'s floor: the one farthest from the walls and from every
/// piece of furniture, so that the avatar is not set down inside a barrel. Where several
/// points have [`CLEAR_ENOUGH`] clear, the one nearest the middle of the room is taken, so
/// that the avatar stands in the room rather than in a corner of it; a room with no such
/// point gives its clearest point all the same.
fn clear_spot(plan: &BuildingPlan, room: &Room) -> (f64, f64) {
  let middle = room.middle();
  let mut best: Option<(f64, f64, (f64, f64))> = None;
  let mut x = room.west + SPOT_STEP / 2.0;

  while x < room.east {
    let mut z = room.north + SPOT_STEP / 2.0;

    while z < room.south {
      let clear = clearance(plan, room, x, z);
      let from_middle = (x - middle.0).hypot(z - middle.1);
      // A point with room enough beats one without; among those with room enough, the
      // nearest the middle wins; among those without, the clearest wins.
      let better = match best {
        None => true,
        Some((known_clear, known_away, _)) => {
          let enough = clear >= CLEAR_ENOUGH;
          let known_enough = known_clear >= CLEAR_ENOUGH;

          if enough != known_enough {
            enough
          } else if enough {
            from_middle < known_away
          } else {
            clear > known_clear
          }
        }
      };

      if better {
        best = Some((clear, from_middle, (x, z)));
      }

      z += SPOT_STEP;
    }

    x += SPOT_STEP;
  }

  best.map_or(middle, |(_, _, spot)| spot)
}

/// The middle of the largest ground-floor room of the building of `kind` nearest
/// (`x`, `y`) on `land`, in tiles east and south, with where that building stands, or
/// `None` if there is none within [`SEARCH_REACH`]. The point is the room's clearest
/// floor, at least [`CLEAR_ENOUGH`] from the walls and the furniture where the room has
/// such a spot.
///
/// # Errors
///
/// [`GameError::Render`] when a landmark near could not be laid out.
pub fn inside_building(
  land: &Land,
  kind: BuildingKind,
  x: f64,
  y: f64,
) -> Result<Option<(f64, f64)>, GameError> {
  let tile = land.world().manifest.tile_size_meters;
  let (east, south) = (x * tile, y * tile);
  let mut nearest: Option<(f64, (f64, f64))> = None;

  for near in land.sites_near(east, south, SEARCH_REACH)? {
    for stood in &near.site.standings {
      let Subject::Building { plan, .. } = &stood.subject else {
        continue;
      };

      if plan.kind != kind {
        continue;
      }

      let Some(room) = plan
        .rooms
        .iter()
        .filter(|room| room.storey == 0)
        .max_by(|a, b| {
          ((a.east - a.west) * (a.south - a.north))
            .total_cmp(&((b.east - b.west) * (b.south - b.north)))
        })
      else {
        continue;
      };
      // From the building's own space to the map's, as `NearBuilding::local` turns back.
      let (spot_x, spot_z) = clear_spot(plan, room);
      let middle = Vec3::new(spot_x, 0.0, spot_z).turned_y(stood.turn);
      let place = (
        stood.x + near.shift.0 + middle.x,
        stood.z + near.shift.1 + middle.z,
      );
      let away = (place.0 - east).hypot(place.1 - south);

      if nearest.is_none_or(|(closest, _)| away < closest) {
        nearest = Some((away, place));
      }
    }
  }

  Ok(nearest.map(|(_, (room_east, room_south))| (room_east / tile, room_south / tile)))
}
