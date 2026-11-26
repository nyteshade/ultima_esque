//! How long a frame may take at a display's refresh rate.

use crate::frame_limit::FrameLimit;

/// Milliseconds in a second.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// With vsync a frame is begun when the display hands over the next picture to draw into,
/// so the time from one frame to the next is one refresh give or take the scheduler's
/// jitter. Measured in the window on a 60 Hz display, the worst frame of a steady second is
/// 16.80 to 17.22 ms against 16.67: at most a thirtieth of a refresh late. A frame that
/// took more than this many refreshes is therefore no jitter: it was begun late enough to
/// be seen, as the 19.4 ms frame of a forty-second run was. A tenth over is three times
/// the jitter measured.
const MISSED_FROM_REFRESHES: f64 = 1.1;

/// The time a frame has at one refresh rate. Every line a frame time is held to comes from
/// here; which rate a run is held to is [`crate::FrameTarget`]'s choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameBudget {
  /// Refreshes a second.
  hertz: f64,
}

impl FrameBudget {
  /// The refresh rate of the display this is built on and for: the 120 Hz of the M3 Max's
  /// built-in panel, which the plan's "120 fps at the display's native resolution" names.
  /// It is what stands in when no display says its rate (`FrameTarget::FALLBACK_HERTZ`),
  /// and a bench held to another rate counts the frames over this one for comparison.
  pub const BUILT_IN_PANEL_HERTZ: f64 = 120.0;

  /// The refresh rate of an ordinary display, and of the external monitors this is run on.
  /// A bench held to another rate counts the frames over this one for comparison.
  pub const ORDINARY_DISPLAY_HERTZ: f64 = 60.0;

  /// The budget at `hertz` refreshes a second, or `None` for a rate that is not a finite
  /// number above zero, which no display has.
  #[must_use]
  pub fn at(hertz: f64) -> Option<Self> {
    (hertz.is_finite() && hertz > 0.0).then_some(Self { hertz })
  }

  /// The budget of the built-in panel ([`FrameBudget::BUILT_IN_PANEL_HERTZ`]).
  #[must_use]
  pub fn built_in_panel() -> Self {
    Self {
      hertz: Self::BUILT_IN_PANEL_HERTZ,
    }
  }

  /// The budget of an ordinary display ([`FrameBudget::ORDINARY_DISPLAY_HERTZ`]).
  #[must_use]
  pub fn ordinary_display() -> Self {
    Self {
      hertz: Self::ORDINARY_DISPLAY_HERTZ,
    }
  }

  /// Refreshes a second.
  #[must_use]
  pub fn hertz(&self) -> f64 {
    self.hertz
  }

  /// How long one frame has, in milliseconds.
  #[must_use]
  pub fn milliseconds(&self) -> f64 {
    MILLISECONDS_PER_SECOND / self.hertz
  }

  /// Whether a frame that took `milliseconds` of work is over the budget: the strict line a
  /// bench holds frames to, where nothing waits for a display.
  #[must_use]
  pub fn is_over(&self, milliseconds: f64) -> bool {
    milliseconds > self.milliseconds()
  }

  /// Whether a frame of `milliseconds` is past this budget's `line`.
  #[must_use]
  pub fn is_past(&self, line: FrameLimit, milliseconds: f64) -> bool {
    match line {
      FrameLimit::Work => self.is_over(milliseconds),
      FrameLimit::Refresh => self.missed_refresh(milliseconds),
    }
  }

  /// Whether a frame begun `milliseconds` after the one before missed its refresh: the line
  /// a window's frames are held to, where vsync makes every frame last a refresh and a
  /// little jitter either side of it is not a stutter.
  #[must_use]
  pub fn missed_refresh(&self, milliseconds: f64) -> bool {
    milliseconds > self.milliseconds() * MISSED_FROM_REFRESHES
  }
}
