//! The dungeon level the avatar is down in, stepped and handed to the scene each frame,
//! and the E key that takes it down and brings it back out.

use render::{Gpu, Scene};

use crate::game_error::GameError;
use crate::life::LifeMoment;
use crate::window::app::use_key::{UseParts, take_built, use_key};
use crate::window::below_frame::BelowFrame;

/// E, if it was pressed since the last frame, and the level a worker has finished
/// building since: a level is taken at the mouth a frame or two after E was pressed
/// there.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the level under the mouth cannot be
/// read.
pub(in crate::window) fn use_and_build(
  parts: UseParts<'_, '_>,
  moment: &LifeMoment,
  flying: bool,
  speak: bool,
) -> Result<(), GameError> {
  if speak {
    use_key(
      UseParts {
        pilot: parts.pilot,
        life: parts.life,
        below: parts.below,
        pending: parts.pending,
        world: parts.world,
        land: parts.land,
      },
      moment,
      flying,
    )?;
  }

  if parts.pending.is_some() {
    take_built(parts.pilot, parts.below, parts.pending)?;
  }

  Ok(())
}

/// Moves the level's vermin on by a frame of `dt` seconds and hands the scene its model,
/// the first time it is asked.
///
/// # Errors
///
/// [`GameError::Render`] if the GPU rejected the upload.
pub(in crate::window) fn step_below(
  below: &mut Option<BelowFrame>,
  dt: f64,
  gpu: &Gpu,
  scene: &mut Scene,
) -> Result<(), GameError> {
  if let Some(below) = below {
    below.step(dt);
    below.add_model(gpu, scene)?;
  }

  Ok(())
}
