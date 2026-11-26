//! Which refresh rate frame times are held to, and where that rate came from.

use crate::frame_budget::FrameBudget;

/// Millihertz in a hertz: winit gives a monitor's refresh rate in thousandths.
const MILLIHERTZ_PER_HERTZ: f64 = 1000.0;

/// Which display a rate was asked of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
  /// The monitor the window is on.
  OfTheWindow,
  /// The system's main display: what a bench with no window asks, having no window.
  Main,
}

/// Where a target rate came from, the strongest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetSource {
  /// `--target-hz` named it.
  Asked,
  /// A display said its refresh rate.
  Monitor(Display),
  /// No display could be read, or the one read did not say its rate:
  /// [`FrameTarget::FALLBACK_HERTZ`] stands in.
  Fallback(Display),
}

/// The refresh rate a run's frame times are held to, with where it came from. The monitor's
/// rate is the default everywhere, in the window and in a bench with no window;
/// `--target-hz` overrides it; a named constant stands in when no display can be read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTarget {
  /// The time a frame has at the rate.
  pub budget: FrameBudget,
  /// Where the rate came from.
  pub source: TargetSource,
}

impl FrameTarget {
  /// The rate frames are held to when no display says its own, in hertz: the 120 Hz of the
  /// built-in panel this is built on, the stricter of the two rates the machine's displays
  /// have, so that a run held to a guess is not passed by a lenient one.
  pub const FALLBACK_HERTZ: f64 = FrameBudget::BUILT_IN_PANEL_HERTZ;

  /// Chooses the target: `asked` (`--target-hz`) when it is a usable rate; otherwise the
  /// rate `display` reported in `millihertz`, as winit gives it; otherwise
  /// [`FrameTarget::FALLBACK_HERTZ`].
  #[must_use]
  pub fn choose(asked: Option<f64>, millihertz: Option<u32>, display: Display) -> Self {
    if let Some(budget) = asked.and_then(FrameBudget::at) {
      return Self {
        budget,
        source: TargetSource::Asked,
      };
    }

    match millihertz.and_then(|rate| FrameBudget::at(f64::from(rate) / MILLIHERTZ_PER_HERTZ)) {
      Some(budget) => Self {
        budget,
        source: TargetSource::Monitor(display),
      },
      None => Self {
        budget: FrameBudget::built_in_panel(),
        source: TargetSource::Fallback(display),
      },
    }
  }

  /// The target in words, as a run prints it: the rate, the time a frame has and where the
  /// rate came from ("60 Hz (16.67 ms a frame), from the main display").
  #[must_use]
  pub fn describe(&self) -> String {
    let name = |display: Display| match display {
      Display::OfTheWindow => "the monitor the window is on",
      Display::Main => "the main display",
    };
    let hertz = self.budget.hertz();
    // A whole rate is written whole; a rate such as 59.94 keeps its hundredths.
    let rate = if hertz.fract() == 0.0 {
      format!("{hertz:.0}")
    } else {
      format!("{hertz:.2}")
    };
    let from = match self.source {
      TargetSource::Asked => "from --target-hz".to_owned(),
      TargetSource::Monitor(display) => format!("from {}", name(display)),
      TargetSource::Fallback(display) => format!(
        "the fallback, since {} did not say its refresh rate",
        name(display)
      ),
    };

    format!(
      "{rate} Hz ({:.2} ms a frame), {from}",
      self.budget.milliseconds()
    )
  }
}
