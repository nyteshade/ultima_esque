//! Every frame's times from one bench run, and the report made from them.

use std::fmt::Write;

use render::{FrameTimes, PassTime, SceneReport, TimedPass};

use super::frame_stats::FrameStats;
use crate::frame_budget::FrameBudget;
use crate::frame_limit::FrameLimit;
use crate::frame_target::FrameTarget;

/// Nanoseconds in a millisecond, for turning GPU pass times into the report's unit.
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// Milliseconds in a second, for turning measured durations into the report's unit.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// A count as a number the report's statistics take.
fn count_of(count: u64) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "a frame's triangles are far below 2^53, which a double holds exactly"
  )]
  let count = count as f64;

  count
}

/// How the timing of a run's frames on the GPU went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TimerUse {
  /// Frames that were drawn and whose GPU times never arrived.
  untimed_frames: u64,
  /// The most frames that were on their way through the pass timer at once.
  most_frames_at_once: usize,
}

/// What one bench run measured, frame by frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BenchRecord {
  /// CPU time of each frame on the frame's own thread, in milliseconds: moving the avatar,
  /// uploading finished chunks, choosing what to draw, recording the pass and handing it to
  /// the GPU. Building chunk meshes is on other threads and is not in it.
  cpu: Vec<f64>,
  /// Wall-clock time of each whole frame, in milliseconds. With no window: from the start of
  /// the CPU work until the GPU has finished the frame. In a window: from one frame's start
  /// to the next.
  whole: Vec<f64>,
  /// GPU time of each part of each frame that was recorded, in milliseconds, by
  /// `TimedPass::index`.
  gpu: [Vec<f64>; TimedPass::COUNT],
  /// GPU time of each whole frame, from its first part's beginning to its last part's end,
  /// in milliseconds, for the frames in which every part that ran was recorded.
  gpu_whole: Vec<f64>,
  /// Parts whose timestamps the GPU did not record.
  gpu_not_recorded: u64,
  /// Parts that were timed, recorded or not.
  gpu_timed: u64,
  /// The most terrain chunks drawn into the shadow maps in one frame.
  most_shadow_chunks: u32,
  /// Terrain chunks built during the run.
  chunks_built: u64,
  /// The most terrain chunks drawn in one frame.
  most_chunks_drawn: u32,
  /// The most terrain chunks in view that were still being built in one frame.
  most_chunks_waiting: u32,
  /// Built terrain chunks let go during the run, to keep within the budget.
  chunks_let_go: u64,
  /// What each frame drew: triangles in the picture, triangles of things in the shadow
  /// maps, draw calls, and copies of models in the picture.
  drawn: Vec<[f64; 4]>,
  /// How the timing of frames on the GPU went. `None` when nothing timed them: the GPU
  /// cannot time passes.
  timer: Option<TimerUse>,
}

impl BenchRecord {
  /// Adds one frame: its CPU time, in seconds, and what preparing it did.
  pub fn frame(&mut self, cpu_seconds: f64, report: SceneReport) {
    self.cpu.push(cpu_seconds * MILLISECONDS_PER_SECOND);
    self.chunks_built += u64::from(report.chunks_built);
    self.most_chunks_drawn = self.most_chunks_drawn.max(report.chunks_drawn);
    self.most_chunks_waiting = self.most_chunks_waiting.max(report.chunks_waiting);
    self.most_shadow_chunks = self.most_shadow_chunks.max(report.shadow_chunks_drawn);
    self.chunks_let_go += u64::from(report.chunks_let_go);
    self.drawn.push([
      count_of(report.triangles_drawn),
      count_of(report.shadow_triangles_drawn),
      f64::from(report.draw_calls),
      f64::from(report.things_drawn),
    ]);
  }

  /// Adds one whole-frame time, in seconds. In a window the first frame has none, since it
  /// has no frame before it to be measured from.
  pub fn whole_frame(&mut self, seconds: f64) {
    self.whole.push(seconds * MILLISECONDS_PER_SECOND);
  }

  /// Adds the GPU times of whole frames as they arrive from the pass timer. In a window
  /// they arrive a few frames after the frames they belong to.
  pub fn passes(&mut self, frames: &[FrameTimes]) {
    for frame in frames {
      for (pass, samples) in TimedPass::ALL.into_iter().zip(&mut self.gpu) {
        match frame.of(pass) {
          PassTime::Nanoseconds(nanoseconds) => {
            samples.push(nanoseconds / NANOSECONDS_PER_MILLISECOND);
            self.gpu_timed += 1;
          }
          PassTime::NotRecorded => {
            self.gpu_not_recorded += 1;
            self.gpu_timed += 1;
          }
          PassTime::NotRun => {}
        }
      }

      if let PassTime::Nanoseconds(nanoseconds) = frame.whole() {
        self
          .gpu_whole
          .push(nanoseconds / NANOSECONDS_PER_MILLISECOND);
      }
    }
  }

  /// Notes, once the run is over and every frame's times were waited for, what the pass
  /// timer has to say: how many frames were drawn whose GPU times never arrived, and the
  /// most frames that were on their way through it at once. With no window that is 1, since
  /// each frame is waited for; in a window it is as many as the display and the GPU let run
  /// ahead. Frames go untimed when their times cannot be read or when the timer has no room
  /// left for one more. A run that never calls this reports that no frame was timed.
  pub fn timer(&mut self, untimed_frames: u64, most_frames_at_once: usize) {
    self.timer = Some(TimerUse {
      untimed_frames,
      most_frames_at_once,
    });
  }

  /// How many frames were recorded.
  #[must_use]
  pub fn frames(&self) -> usize {
    self.cpu.len()
  }

  /// How many whole-frame times were past `budget`'s `line`.
  #[must_use]
  pub fn frames_past(&self, budget: &FrameBudget, line: FrameLimit) -> usize {
    self
      .whole
      .iter()
      .filter(|milliseconds| budget.is_past(line, **milliseconds))
      .count()
  }

  /// One line saying whether the run held `budget`'s rate, and how many frames did not.
  fn held_line(&self, budget: &FrameBudget, line: FrameLimit) -> String {
    let past = self.frames_past(budget, line);

    format!(
      "{:.0} fps ({:.2} ms a frame): {}, {past} of {} whole frames {}",
      budget.hertz(),
      budget.milliseconds(),
      if past == 0 { "held" } else { "NOT held" },
      self.whole.len(),
      match line {
        FrameLimit::Work => "over",
        FrameLimit::Refresh => "missed their refresh",
      }
    )
  }

  /// The report: one row of mean, median, 95th and 99th percentile and worst for the CPU
  /// time, for the GPU time of each part of the frame and of them all, and for the whole
  /// frame; then the counts; then the rate the run was held to and where that rate came
  /// from (`target`), whether it held, and, for comparison, whether each of the two common
  /// rates that is not the target's would have: an ordinary display's 60 Hz and the
  /// built-in panel's 120 Hz. `whole_means` says what the whole-frame row measured in this
  /// run, and `line` which line its times are held to: their own work, or the refreshes of
  /// the display that paced them.
  #[must_use]
  pub fn report(&self, whole_means: &str, target: &FrameTarget, line: FrameLimit) -> String {
    let budget = &target.budget;
    let mut text = String::new();
    let mut rows = vec![("cpu frame".to_owned(), &self.cpu)];

    rows.extend(
      TimedPass::ALL
        .into_iter()
        .zip(&self.gpu)
        .map(|(pass, samples)| (format!("gpu {}", pass.name()), samples)),
    );
    rows.push(("gpu frame".to_owned(), &self.gpu_whole));
    rows.push(("whole frame".to_owned(), &self.whole));

    // Writing to a String cannot fail, so there are no errors to return below.
    let _ = writeln!(
      text,
      "{:<14}{:>9}{:>9}{:>9}{:>9}{:>9}   milliseconds",
      "", "mean", "median", "p95", "p99", "worst"
    );

    for (name, samples) in rows {
      let _ = match FrameStats::of(samples) {
        Some(stats) => writeln!(
          text,
          "{name:<14}{:>9.3}{:>9.3}{:>9.3}{:>9.3}{:>9.3}   {} samples",
          stats.mean, stats.median, stats.p95, stats.p99, stats.worst, stats.count
        ),
        None => writeln!(text, "{name:<14}no samples"),
      };
    }

    let _ = writeln!(text, "whole frame is {whole_means}");
    let _ = writeln!(
      text,
      "gpu frame is from the first part's beginning to the last part's end; the parts overlap \
       on a GPU that sorts one pass into tiles while it shades the one before, so they add up \
       to more"
    );
    let _ = match self.timer {
      Some(timer) => writeln!(
        text,
        "gpu timestamps not recorded: {} of {} timed parts; frames left untimed: {}; most \
         frames being timed at once: {}",
        self.gpu_not_recorded, self.gpu_timed, timer.untimed_frames, timer.most_frames_at_once
      ),
      None => writeln!(text, "no frame was timed on the GPU"),
    };
    let _ = writeln!(
      text,
      "chunks built on the way: {}, let go: {}; most drawn in a frame: {}, and {} into the \
       shadow maps; most in view still being built in a frame: {}",
      self.chunks_built,
      self.chunks_let_go,
      self.most_chunks_drawn,
      self.most_shadow_chunks,
      self.most_chunks_waiting
    );
    for (column, what) in [
      "triangles in the picture",
      "triangles of things in the shadow maps",
      "draw calls for the ground and the things on it",
      "things in the picture",
    ]
    .into_iter()
    .enumerate()
    {
      let column: Vec<f64> = self.drawn.iter().map(|frame| frame[column]).collect();

      if let Some(stats) = FrameStats::of(&column) {
        let _ = writeln!(
          text,
          "{what}, a frame: {:.0} mean, {:.0} most",
          stats.mean, stats.worst
        );
      }
    }

    let _ = writeln!(text, "target: {}", target.describe());
    let _ = writeln!(text, "{}", self.held_line(budget, line));

    for other in [
      FrameBudget::ordinary_display(),
      FrameBudget::built_in_panel(),
    ] {
      if other != *budget {
        let _ = writeln!(text, "for comparison, {}", self.held_line(&other, line));
      }
    }

    text
  }
}
