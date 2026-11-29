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
  ///
  /// This builds both models on the thread that asks, which is the frame's own thread at
  /// startup, and that is allowed here because they are cheap. Measured on this machine
  /// in a release build, five runs each and the median: the ship takes 0.6 ms and the
  /// camp 0.9 ms at quality 2, 1.5 ms together; at quality 1 the two take 1.4 ms. The
  /// first build of a process, which is what startup makes, takes 1.9 ms together, and
  /// 2.9 ms at worst. A frame at 120 a second has 8.3 ms, so this is a fifth of one
  /// frame, once, before the first frame is drawn. A dungeon level is built aside
  /// (`land/dungeon_levels.rs`) because laying one out costs tens of milliseconds; these
  /// do not, and a worker thread and the wait for it would cost more than the build.
  /// `models/examples/life_model_cost.rs` measures them again.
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
