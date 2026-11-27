//! The models of the rigid things life brings: a ship and a camp.

use std::sync::Arc;

use models::{Camp, Cog, LodChain, Modelled};
use render::ModelId;

use crate::land::Land;

/// The models of the rigid things life brings: a ship and a camp, by the numbers the
/// land's book gives them.
pub(super) struct LifeModels {
  /// The ship.
  pub(super) cog: (ModelId, Arc<LodChain>),
  /// The camp.
  pub(super) camp: (ModelId, Arc<LodChain>),
}

impl LifeModels {
  /// The ship's and the camp's models, from the land's book, or `None` on bare ground,
  /// where nothing stands and so nothing is drawn.
  pub(super) fn of(land: Option<&Arc<Land>>) -> Option<Self> {
    land.map(|land| {
      let book = land.book();

      Self {
        cog: book.extra("life/cog", |quality| Cog.lods(quality)),
        camp: book.extra("life/camp", |quality| Camp.lods(quality)),
      }
    })
  }
}
