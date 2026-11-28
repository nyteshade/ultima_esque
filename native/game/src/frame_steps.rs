//! How long each step of one frame took on the program's own thread, to find what made a
//! long frame long.

use std::fmt::Write as _;
use std::time::Instant;

use render::SceneReport;

use crate::life::LifeTimes;
use crate::weather::WeatherTimes;

/// Milliseconds in a second.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Bytes in a megabyte, for the models uploaded.
const BYTES_PER_MEGABYTE: f64 = 1_000_000.0;

/// A count as a double, for the log.
fn count_of(count: u64) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "a frame's bytes and microseconds are far below 2^53, which a double holds exactly"
  )]
  let count = count as f64;

  count
}

/// A frame at least this long, in milliseconds, is logged step by step: six refreshes at
/// 60 Hz, long enough to be seen as a stall rather than a stutter.
pub const LOGGED_FROM_MILLISECONDS: f64 = 100.0;

/// The steps of one frame and how long each took, in the order they ran.
#[derive(Debug, Clone)]
pub struct FrameSteps {
  /// When the frame began.
  began: Instant,
  /// When the last step ended.
  last: Instant,
  /// Each step's name and its time, in milliseconds.
  steps: Vec<(&'static str, f64)>,
}

impl FrameSteps {
  /// A frame that began at `began`, with no step yet.
  #[must_use]
  pub fn from(began: Instant) -> Self {
    Self {
      began,
      last: began,
      steps: Vec::new(),
    }
  }

  /// Ends the step called `name`, which began when the one before it ended.
  pub fn end(&mut self, name: &'static str) {
    let now = Instant::now();

    self.steps.push((
      name,
      now.duration_since(self.last).as_secs_f64() * MILLISECONDS_PER_SECOND,
    ));
    self.last = now;
  }

  /// How long the frame took from its beginning to the end of its last step, in
  /// milliseconds.
  #[must_use]
  pub fn milliseconds(&self) -> f64 {
    self.last.duration_since(self.began).as_secs_f64() * MILLISECONDS_PER_SECOND
  }

  /// Whether the frame was long enough to log ([`LOGGED_FROM_MILLISECONDS`]).
  #[must_use]
  pub fn is_long(&self) -> bool {
    self.milliseconds() >= LOGGED_FROM_MILLISECONDS
  }

  /// One line for the log: frame `index`, its time, each step's, and what `report` says
  /// went to the GPU in it.
  #[must_use]
  pub fn line(&self, index: u64, report: &SceneReport) -> String {
    self.line_with_life(index, report, None)
  }

  /// As [`FrameSteps::line`], with the parts of the life step named too when `life` is
  /// given: what made a long frame long is then in the line itself.
  #[must_use]
  pub fn line_with_life(
    &self,
    index: u64,
    report: &SceneReport,
    life: Option<&LifeTimes>,
  ) -> String {
    self.line_with_parts(index, report, life, None)
  }

  /// As [`FrameSteps::line_with_life`], with the parts of the weather and lights step named
  /// too when `weather` is given: a frame that stalled there says which of its asks it was.
  #[must_use]
  pub fn line_with_parts(
    &self,
    index: u64,
    report: &SceneReport,
    life: Option<&LifeTimes>,
    weather: Option<&WeatherTimes>,
  ) -> String {
    let mut text = format!(
      "frame {index} took {:.1} ms on the program's thread:",
      self.milliseconds()
    );

    for (name, milliseconds) in &self.steps {
      let _ = write!(text, " {name} {milliseconds:.1}");
    }

    if let Some(life) = life {
      let _ = write!(text, " ({})", life.line());
    }

    if let Some(weather) = weather {
      let _ = write!(text, " (weather and lights: {})", weather.line());
    }

    let _ = write!(
      text,
      "; {} chunks uploaded, {} models ({:.1} MB) uploaded in {:.1} ms",
      report.chunks_built,
      report.models_uploaded,
      count_of(report.model_bytes_uploaded) / BYTES_PER_MEGABYTE,
      count_of(report.model_upload_microseconds) / MILLISECONDS_PER_SECOND,
    );

    text
  }
}
