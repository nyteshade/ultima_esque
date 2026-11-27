//! A further `impl Player`: which building and which of its rooms the avatar is in, for
//! the readout.

use models::{BuildingKind, RoomUse};

use super::player::Player;
use crate::land::Walker;

impl Player {
  /// The kind of building the avatar stands in and what the room it stands in is for, or
  /// `None` out of doors: by the same test of being inside that keeps the camera within the
  /// room's walls (`NearBuilding::storey_inside`). The room is `None` where the avatar is
  /// inside the walls but on no room of the plan's: in a doorway or between partitions.
  #[must_use]
  pub fn room_in(&self) -> Option<(BuildingKind, Option<RoomUse>)> {
    let tile = self.world.manifest.tile_size_meters;
    let avatar = self.avatar();
    let (east, south) = (avatar.x * tile, avatar.y * tile);

    self.obstacles.buildings().iter().find_map(|building| {
      let storey = building.storey_inside(east, south, avatar.altitude, Walker::AVATAR.knee)?;
      let local = building.local(east, south);
      let room = building
        .plan
        .rooms
        .iter()
        .find(|room| {
          room.storey == storey
            && (room.west..=room.east).contains(&local.x)
            && (room.north..=room.south).contains(&local.z)
        })
        .map(|room| room.purpose);

      Some((building.plan.kind, room))
    })
  }
}
