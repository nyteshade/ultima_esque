//! `--inside KIND`: where a room of the nearest building of a kind is.

use models::{BuildingKind, Vec3};

use crate::game_error::GameError;
use crate::land::{Land, Subject};

/// How far from `--at` a building of the kind asked for is looked for, in meters: a few
/// kilometers, past the next town in any direction on Meridian, whose landmarks are a
/// kilometer or two apart.
const SEARCH_REACH: f64 = 4000.0;

/// The middle of the largest ground-floor room of the building of `kind` nearest
/// (`x`, `y`) on `land`, in tiles east and south, with where that building stands, or
/// `None` if there is none within [`SEARCH_REACH`].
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
      let middle = Vec3::new(
        f64::midpoint(room.west, room.east),
        0.0,
        f64::midpoint(room.north, room.south),
      )
      .turned_y(stood.turn);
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
