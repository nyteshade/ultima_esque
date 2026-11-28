//! What E does in the window: speak to whoever is near, or go down into a dungeon and
//! come back out of it.

use std::sync::Arc;
use std::thread::JoinHandle;

use world::World;

use crate::game_error::GameError;
use crate::land::Land;
use crate::life::{DungeonView, LifeMoment, LifeRun, below_landmark};
use crate::player::Use;
use crate::window::below_frame::BelowFrame;
use crate::window::pilot::Pilot;

/// A dungeon level being built on a thread of its own, and the mouth it is under.
///
/// A level takes a few tens of milliseconds to build, which is more than a frame has, so
/// the window does not build one on the thread that draws: it asks a worker for it and
/// waits a frame or two at the mouth, as the browser version waits for a place to be
/// built.
pub(in crate::window) struct Pending {
  /// The mouth the level is under, as its place in the manifest's list.
  mouth: usize,
  /// The thread building it.
  worker: JoinHandle<Result<Option<DungeonView>, GameError>>,
}

impl Pending {
  /// Asks a worker thread for the first level under the mouth whose place in the
  /// manifest's list is `mouth`.
  pub(in crate::window) fn start(world: &Arc<World>, land: &Arc<Land>, mouth: usize) -> Self {
    let (world, land) = (Arc::clone(world), Arc::clone(land));
    let name = world
      .manifest
      .landmarks
      .get(mouth)
      .map_or_else(String::new, |landmark| landmark.name.clone());
    let worker = std::thread::spawn(move || below_landmark(&world, &land, &name));

    Self { mouth, worker }
  }

  /// The level, once the worker has built it; `None` while it is still being built.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] or [`GameError::Rules`] when the world cannot be read where the
  /// landmark is.
  pub(in crate::window) fn finished(
    self,
  ) -> Option<Result<Option<(DungeonView, usize)>, GameError>> {
    if !self.worker.is_finished() {
      return None;
    }

    let mouth = self.mouth;

    Some(
      self
        .worker
        .join()
        .unwrap_or_else(|_| Err(GameError::Argument("the level's builder failed".to_owned())))
        .map(|view| view.map(|view| (view, mouth))),
    )
  }
}

/// What E acts on: the player at the controls, everything alive, the level the avatar is
/// down in, the level being built, and the world and land a level is built from.
pub(in crate::window) struct UseParts<'a, 'world> {
  /// Who moves the camera: the player, or a route that never uses E.
  pub pilot: &'a mut Pilot,
  /// Everything alive in the world.
  pub life: &'a mut LifeRun<'world>,
  /// The level the avatar is down in, as the frame draws it.
  pub below: &'a mut Option<BelowFrame>,
  /// The level being built on a worker thread.
  pub pending: &'a mut Option<Pending>,
  /// The world.
  pub world: &'a Arc<World>,
  /// What stands on its land, which a level is built from.
  pub land: Option<&'a Arc<Land>>,
}

/// E: goes down into the dungeon under the cave or ruins mouth at hand, comes back out of
/// the one the avatar is down in, or speaks to whoever is near, as the browser version's
/// `use` does. A person nearer than the mouth is spoken to first.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the level under the mouth cannot be
/// read.
pub(in crate::window) fn use_key(
  parts: UseParts<'_, '_>,
  moment: &LifeMoment,
  flying: bool,
) -> Result<(), GameError> {
  let UseParts {
    pilot,
    life,
    below,
    pending,
    world,
    land,
  } = parts;
  let hail = life.hail(moment, flying).map(|hail| hail.away);
  let Some(player) = pilot.player_mut() else {
    return Ok(());
  };

  match player.use_at(hail) {
    Use::Enter => {
      let (Some(mouth), Some(land)) = (player.mouth_at(), land) else {
        return Ok(());
      };

      // A level a worker has already built is taken at once. One that is not built yet
      // is asked for and waited for at the mouth: `below_view` takes what is built and
      // never builds one itself, because a level costs more than a frame has.
      if let Some(view) = player.below_view(mouth)? {
        player.enter_below_with(view, mouth);
        *below = player
          .below()
          .map(|below| BelowFrame::new(below.view.clone()));
      } else {
        *pending = Some(Pending::start(world, land, mouth));
      }
    }
    Use::Leave => {
      player.leave_below();
      *below = None;
    }
    Use::Elsewhere => life.speak(moment, flying),
  }

  Ok(())
}

/// Takes the avatar down into the level a worker has finished building, if one has.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world could not be read where the
/// landmark is.
pub(in crate::window) fn take_built(
  pilot: &mut Pilot,
  below: &mut Option<BelowFrame>,
  pending: &mut Option<Pending>,
) -> Result<(), GameError> {
  let Some(building) = pending.take() else {
    return Ok(());
  };
  let Some(built) = building.finished() else {
    // Still being built: asked again next frame.
    return Ok(());
  };
  let Some((view, mouth)) = built? else {
    return Ok(());
  };
  let Some(player) = pilot.player_mut() else {
    return Ok(());
  };

  player.enter_below_with(view, mouth);
  *below = player
    .below()
    .map(|below| BelowFrame::new(below.view.clone()));

  Ok(())
}
