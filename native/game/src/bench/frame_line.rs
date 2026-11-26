//! One frame's line in a frame log.

use render::SceneReport;

/// What stands in a frame log where a GPU pass or the GPU's frame has no time: the GPU did
/// not record it, or cannot time passes at all.
const NO_TIME: &str = "-";

/// The columns every frame log starts with, before one column per GPU pass.
const LEADING_COLUMNS: [&str; 5] = ["frame", "began_unix_ms", "began_ms", "cpu_ms", "whole_ms"];

/// The columns every frame log ends with, after the GPU passes: first when the GPU began
/// and ended the frame, by its own clock, then the counts.
const TRAILING_COLUMNS: [&str; 6] = [
  "gpu_frame_began_ms",
  "gpu_frame_ended_ms",
  "chunks_uploaded",
  "chunks_drawn",
  "shadow_chunks_drawn",
  "triangles",
];

/// What one frame of a bench measured.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameLine {
  /// Which frame of the route, counted from 0.
  pub index: u64,
  /// When the frame began, in milliseconds since the start of 1970 by the system's clock:
  /// for setting a long frame beside what else the machine was doing at that moment.
  pub began_unix_milliseconds: f64,
  /// When the frame began, in milliseconds since the run's first frame began, by the
  /// computer's steady clock: the clock `cpu_milliseconds` and `whole_milliseconds` are
  /// measured on, which the system's clock is not held to.
  pub began_milliseconds: f64,
  /// CPU time of the frame, in milliseconds: from its beginning until it had been handed to
  /// the GPU.
  pub cpu_milliseconds: f64,
  /// Wall-clock time of the whole frame, in milliseconds: the CPU work and then the wait
  /// until the GPU has finished.
  pub whole_milliseconds: f64,
  /// GPU time of each pass, in milliseconds, in the order of the log's header. `None` for a
  /// pass the GPU did not record.
  pub gpu_milliseconds: Vec<Option<f64>>,
  /// When the GPU began the frame's first pass and when it ended its last, in milliseconds
  /// on the GPU's own clock, which counts from a moment of its own. `None` when the GPU did
  /// not record every pass. Over a run these tell a frame the GPU began late from one whose
  /// end was reported late (`tools/gpu-watch/join-frames.mjs` works that out).
  pub gpu_span_milliseconds: Option<(f64, f64)>,
  /// What preparing the frame did: chunks uploaded and drawn, into the picture and into the
  /// shadow maps, and triangles drawn.
  pub report: SceneReport,
}

impl FrameLine {
  /// The header line of a log whose frames carry a time for each of `passes`.
  #[must_use]
  pub fn header(passes: &[&str]) -> String {
    let passes = passes.iter().map(|pass| format!("gpu_{pass}_ms"));

    LEADING_COLUMNS
      .iter()
      .map(|column| (*column).to_owned())
      .chain(passes)
      .chain(TRAILING_COLUMNS.iter().map(|column| (*column).to_owned()))
      .collect::<Vec<_>>()
      .join("\t")
  }

  /// The line as the log holds it: times to a thousandth of a millisecond, columns separated
  /// by tabs.
  #[must_use]
  pub fn text(&self) -> String {
    let time = |time: Option<f64>| match time {
      Some(milliseconds) => format!("{milliseconds:.3}"),
      None => NO_TIME.to_owned(),
    };
    let passes = self.gpu_milliseconds.iter().copied().map(time);
    let (gpu_began, gpu_ended) = self.gpu_span_milliseconds.unzip();

    [
      self.index.to_string(),
      format!("{:.3}", self.began_unix_milliseconds),
      format!("{:.3}", self.began_milliseconds),
      format!("{:.3}", self.cpu_milliseconds),
      format!("{:.3}", self.whole_milliseconds),
    ]
    .into_iter()
    .chain(passes)
    .chain([
      time(gpu_began),
      time(gpu_ended),
      self.report.chunks_built.to_string(),
      self.report.chunks_drawn.to_string(),
      self.report.shadow_chunks_drawn.to_string(),
      self.report.triangles_drawn.to_string(),
    ])
    .collect::<Vec<_>>()
    .join("\t")
  }
}
