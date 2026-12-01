//! Landing: the avatar brought back to the ground, on the nearest open ground below.

use std::f64::consts::TAU;
use std::sync::Arc;

use rules::avatar::AvatarWorld;
use world::WorldSampler;
use world::js_number::{cos, sin};

use super::player::Player;
use crate::game_error::GameError;

/// How many rings round the avatar open ground to land on is looked along, each
/// [`LANDING_RING`] further out: sixteen, out to 8 m, a step or two to the side of a
/// trunk, a roof or a stall. Over a wood or a town something solid is nearly always right
/// below, and a landing refused for it made Ctrl seem not to answer.
const LANDING_RINGS: u32 = 16;

/// How far apart the rings looked along are, in tiles: half a meter, under the avatar's
/// own width, so no gap it fits through is stepped over.
const LANDING_RING: f64 = 0.05;

/// Places tried on each ring.
const LANDING_STEPS: u32 = 16;

impl Player {
  /// Asks to land: on the ground below if it can be stood on and nothing solid stands
  /// there, or else on the nearest open ground within [`LANDING_RINGS`]. With none in
  /// reach the avatar says it cannot land here and flies on, and lands at the first open
  /// ground it comes over, unless it is asked to fly again first.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or
  /// [`GameError::Render`] when what stands below cannot be worked out.
  pub fn land(&mut self) -> Result<(), GameError> {
    if !self.avatar.flying {
      return Ok(());
    }

    let world = Arc::clone(&self.world);
    let sampler = WorldSampler::new(&world)?;

    for ring in 0..=LANDING_RINGS {
      let reach = f64::from(ring) * LANDING_RING;
      let steps = if ring == 0 { 1 } else { LANDING_STEPS };

      for step in 0..steps {
        let turn = f64::from(step) / f64::from(steps) * TAU;
        let (x, y) = (
          self.avatar.x + cos(turn) * reach,
          self.avatar.y + sin(turn) * reach,
        );

        if self.lands_at(&sampler, x, y)? {
          self.landing_wanted = false;

          return Ok(());
        }
      }
    }

    self.avatar.refuse_landing();
    self.landing_wanted = true;

    Ok(())
  }

  /// Lands where the avatar is if a landing asked for earlier was refused and the ground
  /// below is open now. To be called once a frame.
  ///
  /// # Errors
  ///
  /// As [`Player::land`].
  pub(super) fn land_if_wanted(&mut self) -> Result<(), GameError> {
    if !self.landing_wanted {
      return Ok(());
    }

    if !self.avatar.flying {
      self.landing_wanted = false;

      return Ok(());
    }

    let world = Arc::clone(&self.world);
    let sampler = WorldSampler::new(&world)?;
    let (x, y) = (self.avatar.x, self.avatar.y);

    if self.lands_at(&sampler, x, y)? {
      self.landing_wanted = false;
    }

    Ok(())
  }

  /// Sets the avatar down at `x`, `y`, in tiles, if the ground there can be stood on and
  /// nothing solid stands on it; says whether it did.
  fn lands_at(&mut self, sampler: &WorldSampler<'_>, x: f64, y: f64) -> Result<bool, GameError> {
    if self.obstacles.blocked(sampler, x, y)? {
      return Ok(false);
    }

    let sea = self.sea_after(0.0);
    let (from_x, from_y) = (self.avatar.x, self.avatar.y);

    self.avatar.x = x;
    self.avatar.y = y;
    self.avatar.land(&AvatarWorld {
      manifest: &self.world.manifest,
      sampler,
      collision: self.obstacles.ground(),
      sea,
    });

    if self.avatar.flying {
      self.avatar.x = from_x;
      self.avatar.y = from_y;
    }

    Ok(!self.avatar.flying)
  }
}
