//! The frame time that is shown on screen and logged.

use crate::frame_budget::FrameBudget;

/// How often the figures are refreshed, in seconds. Once a second is slow enough to read and
/// to keep the log short, and long enough to average over a hundred frames or so.
const PERIOD_SECONDS: f64 = 1.0;

/// Milliseconds in a second.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// What the frames of one period came to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSummary {
  /// How many frames the period held.
  pub frames: u32,
  /// Mean time from one frame to the next, in milliseconds.
  pub mean_milliseconds: f64,
  /// The longest time from one frame to the next, in milliseconds.
  pub worst_milliseconds: f64,
  /// The rate the frames were held to, in refreshes a second: that of the monitor the
  /// window was on when the period ended.
  pub target_hertz: f64,
  /// How many of the frames missed a refresh at that rate (`FrameBudget::missed_refresh`).
  /// A steady picture has none, whatever the mean.
  pub missed: u32,
}

impl FrameSummary {
  /// Frames a second at the mean frame time.
  #[must_use]
  pub fn frames_per_second(&self) -> f64 {
    MILLISECONDS_PER_SECOND / self.mean_milliseconds
  }

  /// The lines shown on screen, which hold digits only: the mean frame time in milliseconds
  /// to two places; the frame rate as a whole number; then the target rate, how many frames
  /// missed it in the period and the worst frame in milliseconds to one place.
  #[must_use]
  pub fn overlay_lines(&self) -> [String; 3] {
    [
      format!("{:.2}", self.mean_milliseconds),
      format!("{:.0}", self.frames_per_second()),
      format!(
        "{:.0} {} {:.1}",
        self.target_hertz, self.missed, self.worst_milliseconds
      ),
    ]
  }

  /// The same in words, for the log: the mean, the worst and the rate, then the target and
  /// how many frames missed it.
  #[must_use]
  pub fn log_line(&self) -> String {
    format!(
      "frame {:.2} ms mean, {:.2} ms worst, {:.0} fps over {} frames; target {:.0} Hz ({:.2} ms): \
       {} missed",
      self.mean_milliseconds,
      self.worst_milliseconds,
      self.frames_per_second(),
      self.frames,
      self.target_hertz,
      MILLISECONDS_PER_SECOND / self.target_hertz,
      self.missed
    )
  }
}

/// Gathers frame times and gives a summary once a second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameMeter {
  /// Frames gathered in the present period.
  frames: u32,
  /// Their times added up, in seconds.
  total_seconds: f64,
  /// The longest of them, in seconds.
  worst_seconds: f64,
  /// How many of them missed a refresh.
  missed: u32,
}

impl FrameMeter {
  /// Adds one frame's time, in seconds since the frame before, held to `budget`: the time a
  /// frame has on the monitor the window is on now. Returns the period's summary when this
  /// frame completes a period of one second, and starts the next period.
  pub fn frame(&mut self, seconds: f64, budget: &FrameBudget) -> Option<FrameSummary> {
    self.frames += 1;
    self.total_seconds += seconds;
    self.worst_seconds = self.worst_seconds.max(seconds);
    self.missed += u32::from(budget.missed_refresh(seconds * MILLISECONDS_PER_SECOND));

    if self.total_seconds < PERIOD_SECONDS {
      return None;
    }

    let summary = FrameSummary {
      frames: self.frames,
      mean_milliseconds: self.total_seconds / f64::from(self.frames) * MILLISECONDS_PER_SECOND,
      worst_milliseconds: self.worst_seconds * MILLISECONDS_PER_SECOND,
      target_hertz: budget.hertz(),
      missed: self.missed,
    };

    *self = Self::default();

    Some(summary)
  }
}
