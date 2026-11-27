//! A further `impl Player`: which building's room the avatar is in, for the sound.

use models::BuildingKind;

use super::player::Player;
use crate::land::Walker;

impl Player {
  /// The kind of building whose room the avatar stands in, or `None` out of doors: by the
  /// same test of being inside that keeps the camera within the room's walls
  /// (`NearBuilding::storey_inside`). A roof is overhead, and the hearth is heard.
  #[must_use]
  pub fn room_kind(&self) -> Option<BuildingKind> {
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
      .map(|building| building.plan.kind)
  }
}
