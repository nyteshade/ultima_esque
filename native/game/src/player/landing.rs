//! Landing: the avatar brought back to the ground, if the ground below can be stood on.

use rules::avatar::AvatarWorld;
use world::WorldSampler;

use super::player::Player;
use crate::game_error::GameError;

impl Player {
  /// Returns to the ground, if the ground below can be stood on and nothing solid stands
  /// there. Over ground that cannot be stood on the avatar flies on and says so; over a
  /// trunk or a roof it flies on and says nothing, since only `rules::avatar` can put up
  /// its notice (it would need `AvatarState::refuse_landing`, public).
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or
  /// [`GameError::Render`] when what stands below cannot be worked out.
  pub fn land(&mut self) -> Result<(), GameError> {
    let sampler = WorldSampler::new(&self.world)?;
    let sea = self.sea_after(0.0);
    let ground = self
      .obstacles
      .ground()
      .ground_at(&sampler, &sea, self.avatar.x, self.avatar.y)
      * self.world.manifest.tile_size_meters;

    if self
      .obstacles
      .solid_at(self.avatar.x, self.avatar.y, ground)?
      .is_some()
    {
      return Ok(());
    }

    self.avatar.land(&AvatarWorld {
      manifest: &self.world.manifest,
      sampler: &sampler,
      collision: self.obstacles.ground(),
      sea,
    });

    Ok(())
  }
}
