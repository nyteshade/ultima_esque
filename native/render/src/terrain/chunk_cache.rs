//! Which built chunks are kept, and which are let go.

/// The built chunks of one world, kept up to a budget. `T` is whatever a built chunk is: GPU
/// buffers in the renderer, anything at all in a test, since nothing here touches a GPU.
///
/// A chunk is named by its position in `ChunkGrid::index_of`'s order. The budget is at least
/// what one view can need (`GroundReach::chunk_budget`), so letting chunks go never takes one
/// that is in view.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkCache<T> {
  /// Each chunk once built, by position.
  slots: Vec<Option<T>>,
  /// How many of `slots` are filled.
  held: usize,
  /// The most chunks kept once [`ChunkCache::let_go`] has run.
  budget: usize,
}

impl<T> ChunkCache<T> {
  /// An empty cache for a map of `chunk_count` chunks that keeps at most `budget` of them.
  #[must_use]
  pub fn new(chunk_count: usize, budget: usize) -> Self {
    Self {
      slots: (0..chunk_count).map(|_| None).collect(),
      held: 0,
      budget,
    }
  }

  /// The built chunk at a position, or `None` if it is not built, was let go, or the map has
  /// no such chunk.
  #[must_use]
  pub fn get(&self, position: usize) -> Option<&T> {
    self.slots.get(position).and_then(Option::as_ref)
  }

  /// How many chunks are held.
  #[must_use]
  pub fn held(&self) -> usize {
    self.held
  }

  /// The most chunks kept once [`ChunkCache::let_go`] has run.
  #[must_use]
  pub fn budget(&self) -> usize {
    self.budget
  }

  /// Keeps a built chunk, in place of any already kept at that position. A position the map
  /// does not have is ignored.
  pub fn keep(&mut self, position: usize, chunk: T) {
    if let Some(slot) = self.slots.get_mut(position) {
      if slot.is_none() {
        self.held += 1;
      }

      *slot = Some(chunk);
    }
  }

  /// Lets go of chunks until no more than the budget are held, and returns how many went.
  ///
  /// Only chunks for which `in_view` is false are let go, the one with the greatest `reach`
  /// (its distance from the camera, in any unit) first. If everything held is in view,
  /// nothing goes, whatever the budget.
  pub fn let_go(&mut self, in_view: impl Fn(usize) -> bool, reach: impl Fn(usize) -> f64) -> usize {
    if self.held <= self.budget {
      return 0;
    }

    let mut out_of_view: Vec<(usize, f64)> = self
      .slots
      .iter()
      .enumerate()
      .filter(|(position, slot)| slot.is_some() && !in_view(*position))
      .map(|(position, _)| (position, reach(position)))
      .collect();
    let over = self.held - self.budget;

    // Furthest first. A reach that is not a number sorts as the furthest of all.
    out_of_view.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut gone = 0;

    for (position, _) in out_of_view.into_iter().take(over) {
      if let Some(slot) = self.slots.get_mut(position) {
        *slot = None;
        self.held -= 1;
        gone += 1;
      }
    }

    gone
  }
}
