//! The copies of each model at each level that each view draws this frame.

use crate::shadow::CASCADE_COUNT;
use crate::things::placed_thing::ModelId;
use crate::things::thing_instance::ThingInstance;
use crate::things::thing_levels::THING_LEVELS;

/// How many lists of draws a frame has: two for the picture and one for each shadow map.
pub(super) const VIEWS: usize = 2 + CASCADE_COUNT;

/// The place among the views of what the picture shows whole; shadow map `k` is at
/// `1 + k`.
pub(super) const PICTURE: usize = 0;

/// The place among the views of what the picture shows only some pixels of: a thing
/// changing its level of detail, or one a few pixels wide. These are drawn by a shader
/// that leaves pixels out, which the GPU cannot sort out hidden surfaces for before it
/// shades them; everything else is kept clear of that cost by being drawn apart.
pub(super) const PICTURE_FADING: usize = 1 + CASCADE_COUNT;

/// One draw: so many copies of one level of one model, one after another in the frame's
/// instance buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Draw {
  /// Which model.
  pub(super) model: ModelId,
  /// Which level, 0 the finest.
  pub(super) level: u8,
  /// Where its first copy is in the instance buffer.
  pub(super) first: u32,
  /// How many copies.
  pub(super) count: u32,
}

/// Copies sorted as they are chosen, by view, model and level, so that each model's level
/// is drawn by one call per view however many chunks its copies stand in.
#[derive(Default)]
pub(super) struct Buckets {
  /// One list per view, model and level, at `(view * models + model) * levels + level`.
  /// The lists keep their room from frame to frame.
  lists: Vec<Vec<ThingInstance>>,
  /// How many models the lists have room for.
  models: usize,
  /// The lists that hold something this frame.
  touched: Vec<u32>,
}

impl Buckets {
  /// Makes room for `models` models, emptying every list. A no-op when the room is there.
  pub(super) fn fit(&mut self, models: usize) {
    if models != self.models {
      self.models = models;
      self.lists.clear();
      self
        .lists
        .resize_with(VIEWS * models * THING_LEVELS, Vec::new);
      self.touched.clear();
    }
  }

  /// Adds one copy of `model` at `level` to `view`. A model or a view there is no room
  /// for is left out.
  pub(super) fn push(&mut self, view: usize, model: ModelId, level: u8, copy: ThingInstance) {
    let at = (view * self.models + model.0 as usize) * THING_LEVELS + usize::from(level);

    if view < VIEWS
      && (model.0 as usize) < self.models
      && usize::from(level) < THING_LEVELS
      && let Some(list) = self.lists.get_mut(at)
    {
      if list.is_empty() {
        // At most a few thousand lists: the place fits.
        self.touched.push(u32::try_from(at).unwrap_or(u32::MAX));
      }

      list.push(copy);
    }
  }

  /// Empties every list into `staged`, one model's level after another, and says what to
  /// draw for each view.
  pub(super) fn drain(&mut self, staged: &mut Vec<ThingInstance>, draws: &mut [Vec<Draw>; VIEWS]) {
    self.touched.sort_unstable();

    for at in self.touched.drain(..) {
      let at = at as usize;
      let Some(list) = self.lists.get_mut(at) else {
        continue;
      };
      let (view_and_model, level) = (at / THING_LEVELS, at % THING_LEVELS);
      let (view, model) = (
        view_and_model / self.models.max(1),
        view_and_model % self.models.max(1),
      );
      // A frame draws far fewer than 2^32 copies, and a store holds far fewer models.
      let count = |length: usize| u32::try_from(length).unwrap_or(u32::MAX);

      if let Some(draws) = draws.get_mut(view) {
        draws.push(Draw {
          model: ModelId(count(model)),
          level: u8::try_from(level).unwrap_or(0),
          first: count(staged.len()),
          count: count(list.len()),
        });
      }

      staged.append(list);
    }
  }
}
