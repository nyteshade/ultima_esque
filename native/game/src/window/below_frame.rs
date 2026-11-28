//! The dungeon level the avatar is down in, as the window's frame draws it.

use std::sync::Arc;

use models::LodChain;
use render::{Lamp, LitRoom, LooseThing, ModelId};
use world::rng::Mulberry32;

use crate::life::DungeonView;

/// The seed of the numbers a dungeon's rats are handed as they scurry: any fixed number
/// serves, so that the same level gives the same vermin every run.
const VERMIN_SEED: u32 = 0x7261_7473;

/// The dungeon level the avatar is down in, as a frame draws it: its model, its torches,
/// the room its light is its own in, and its vermin.
pub(in crate::window) struct BelowFrame {
  /// The level, its vermin, its model, its torches and its room.
  pub(in crate::window) view: DungeonView,
  /// The numbers its vermin are handed as they scurry.
  draws: Mulberry32,
  /// This frame's vermin.
  living: Vec<render::Living>,
  /// Whether the scene has been handed the level's model.
  added: bool,
}

impl BelowFrame {
  /// The level of `view`, its vermin not yet moved.
  pub(in crate::window) fn new(view: DungeonView) -> Self {
    Self {
      view,
      draws: Mulberry32::new(VERMIN_SEED),
      living: Vec::new(),
      added: false,
    }
  }

  /// Moves the level's vermin on by a frame of `dt` seconds.
  pub(in crate::window) fn step(&mut self, dt: f64) {
    let draws = &mut self.draws;

    self.living.clear();
    self
      .view
      .life
      .step(dt, &mut || draws.next_f64(), &mut self.living);
  }

  /// This frame's vermin.
  pub(in crate::window) fn living(&self) -> &[render::Living] {
    &self.living
  }

  /// The level's torches.
  pub(in crate::window) fn lamps(&self) -> &[Lamp] {
    &self.view.lamps
  }

  /// The level as the one room its light is its own in.
  pub(in crate::window) fn rooms(&self) -> [LitRoom; 1] {
    [self.view.room]
  }

  /// The level as a thing on the map.
  pub(in crate::window) fn thing(&self) -> LooseThing {
    self.view.thing()
  }

  /// The level's model, by the number the land's book gives it.
  pub(in crate::window) fn model(&self) -> (ModelId, Arc<LodChain>) {
    (self.view.model.0, Arc::clone(&self.view.model.1))
  }

  /// Hands the scene the level's model, the first time it is asked.
  ///
  /// # Errors
  ///
  /// [`crate::game_error::GameError::Render`] if the GPU rejected the upload.
  pub(in crate::window) fn add_model(
    &mut self,
    gpu: &render::Gpu,
    scene: &mut render::Scene,
  ) -> Result<(), crate::game_error::GameError> {
    if !self.added {
      let (id, chain) = self.model();

      scene.add_model(gpu, id, &chain)?;
      self.added = true;
    }

    Ok(())
  }
}
