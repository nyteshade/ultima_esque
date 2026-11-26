//! The GPU times of every part of one frame.

use super::pass_time::PassTime;
use super::timed_pass::TimedPass;

/// What the GPU's timestamps said about one frame, part by part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTimes {
  /// Each part's time, by [`TimedPass::index`].
  times: [PassTime; TimedPass::COUNT],
  /// From the first part's beginning to the last part's end.
  whole: PassTime,
  /// When the first part began and when the last part ended, in nanoseconds on the GPU's own
  /// clock. `None` unless `whole` is a time.
  span: Option<(f64, f64)>,
}

impl FrameTimes {
  /// A frame from each part's time, in the order of [`TimedPass::ALL`], and the time from
  /// the first part's beginning to the last part's end. For the timer, and for tests of
  /// what reads the times.
  #[must_use]
  pub fn new(times: [PassTime; TimedPass::COUNT], whole: PassTime) -> Self {
    Self {
      times,
      whole,
      span: None,
    }
  }

  /// The same frame, knowing also when its first part began and its last part ended: both in
  /// nanoseconds on the GPU's own clock, as the timestamps give them.
  #[must_use]
  pub fn spanning(mut self, began_nanoseconds: f64, ended_nanoseconds: f64) -> Self {
    self.span = Some((began_nanoseconds, ended_nanoseconds));

    self
  }

  /// The time of one part.
  #[must_use]
  pub fn of(&self, pass: TimedPass) -> PassTime {
    // `index` is always below `COUNT`, the array's length.
    self
      .times
      .get(pass.index())
      .copied()
      .unwrap_or(PassTime::NotRun)
  }

  /// How long the GPU spent on the frame: from the beginning of its first part to the end
  /// of its last.
  ///
  /// This is not the parts added up. A GPU that sorts a pass's triangles into tiles before
  /// it shades them (Apple's) begins the next pass's sorting while the last one is still
  /// being shaded, so the parts overlap and their sum is longer than the frame.
  #[must_use]
  pub fn whole(&self) -> PassTime {
    self.whole
  }

  /// When the GPU began the frame's first part and when it ended its last, in nanoseconds
  /// on the GPU's own clock, or `None` for a frame with no whole time.
  ///
  /// That clock runs at the rate of the computer's but counts from a moment of its own, so
  /// one of these says nothing alone. Set beside when the frame was submitted and when the
  /// wait for it returned, over a run of frames, they show whether a frame that took long
  /// was begun late by the GPU or reported late to the program.
  #[must_use]
  pub fn span(&self) -> Option<(f64, f64)> {
    self.span
  }
}
