//! Which line a frame's time is held to.

/// Which line a frame's time is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameLimit {
  /// The frame's own work, with nothing waiting for a display: over the budget is over
  /// ([`crate::FrameBudget::is_over`]). A bench with no window.
  Work,
  /// The time from one frame to the next where a display paces them: only a missed refresh
  /// counts ([`crate::FrameBudget::missed_refresh`]). A window.
  Refresh,
}
