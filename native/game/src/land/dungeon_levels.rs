//! Every dungeon level the land has laid out, kept once under the name its model is
//! kept under.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use models::DungeonLevel;
use rules::interiors::dungeon::LevelPlan;

/// One level laid out: its plan (its walls, torches, chambers and vermin seed) and the
/// level the game walks. Neither changes once made, so one copy serves every ask under
/// every mouth of its dungeon.
type LaidOut = (Arc<LevelPlan>, Arc<DungeonLevel>);

/// Every dungeon level the land has laid out, by the name its model is kept under in
/// the [`ModelBook`](super::ModelBook) (`level_model_name` in `life/dungeon_view.rs`).
///
/// Laying a level out costs as much as building its model: a few hundred milliseconds
/// in a debug build. A thread that may build lays a level out once and keeps it
/// ([`DungeonLevels::laid_out`]), and the thread that draws only ever reads what is
/// kept ([`DungeonLevels::kept`]), as it does for a model not built yet. What hangs off
/// the mouth's own ground (the floor's place, the torches hung from it, the eye, the
/// room) and the vermin, which move while the avatar is down, are made cheaply from
/// what is kept on each ask.
pub struct DungeonLevels {
  /// Each level, by name, in a cell filled the first time the name is laid out.
  levels: Mutex<BTreeMap<String, Arc<OnceLock<LaidOut>>>>,
  /// How many levels have been laid out here: a test reads it to see that a second
  /// ask laid nothing out again.
  layouts: AtomicUsize,
}

impl DungeonLevels {
  /// Nothing laid out yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// The plan and the level of the dungeon level kept under `name`, laying it out and
  /// keeping it if it is not kept yet. `build` is called the first time the name is
  /// asked for, and only once however many threads ask at the same moment.
  pub fn laid_out(&self, name: &str, build: impl FnOnce() -> (LevelPlan, DungeonLevel)) -> LaidOut {
    let cell = {
      // A thread that panicked while holding the list left it whole: an entry is added
      // in one step, as in `ModelBook::extra`.
      let mut levels = self.levels.lock().unwrap_or_else(PoisonError::into_inner);
      let cell = levels
        .entry(name.to_owned())
        .or_insert_with(|| Arc::new(OnceLock::new()));

      Arc::clone(cell)
    };
    let (plan, level) = cell.get_or_init(|| {
      self.layouts.fetch_add(1, Ordering::Relaxed);
      let (plan, level) = build();

      (Arc::new(plan), Arc::new(level))
    });

    (Arc::clone(plan), Arc::clone(level))
  }

  /// The plan and the level kept under `name`, as [`DungeonLevels::laid_out`] gives
  /// them, if the level has been laid out already; `None` if it has not, and nothing
  /// is laid out.
  #[must_use]
  pub fn kept(&self, name: &str) -> Option<LaidOut> {
    let levels = self.levels.lock().unwrap_or_else(PoisonError::into_inner);
    let (plan, level) = levels.get(name)?.get()?;

    Some((Arc::clone(plan), Arc::clone(level)))
  }

  /// How many levels have been laid out here, however many times they have been asked
  /// for since.
  #[must_use]
  pub fn layouts(&self) -> usize {
    self.layouts.load(Ordering::Relaxed)
  }
}

impl Default for DungeonLevels {
  fn default() -> Self {
    Self {
      levels: Mutex::new(BTreeMap::new()),
      layouts: AtomicUsize::new(0),
    }
  }
}
