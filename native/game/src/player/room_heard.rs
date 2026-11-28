//! A further `impl Player`: which building's room the avatar is in, for the sound.

use super::player::Player;
use crate::land::Walker;
use crate::sound::HeardRoom;

impl Player {
  /// The room the avatar stands in, or `None` out of doors: by the same test of being
  /// inside that keeps the camera within the room's walls (`NearBuilding::storey_inside`).
  /// A roof is overhead, and a hearth is heard where the building's plan has one.
  #[must_use]
  pub fn heard_room(&self) -> Option<HeardRoom> {
    if let Some(below) = &self.below {
      return Some(HeardRoom::below(below.style()));
    }

    let tile = self.world.manifest.tile_size_meters;
    let avatar = self.avatar();
    let (east, south) = (avatar.x * tile, avatar.y * tile);

    self
      .obstacles
      .buildings()
      .iter()
      .find(|building| {
        building
          .storey_inside(east, south, avatar.altitude, Walker::AVATAR.knee)
          .is_some()
      })
      .map(|building| HeardRoom::of(&building.plan))
  }
}
