//! The record of a bench run and its report.

use game::{BenchRecord, Display, FrameBudget, FrameLimit, FrameTarget};
use render::{FrameTimes, PassTime, SceneReport, TimedPass};

/// A target of `hertz`, as `--target-hz` would ask it.
fn asked(hertz: f64) -> FrameTarget {
  FrameTarget::choose(Some(hertz), None, Display::Main)
}

/// A frame that built `built` chunks and drew `drawn`.
fn report(built: u32, drawn: u32) -> SceneReport {
  SceneReport {
    chunks_built: built,
    chunks_drawn: drawn,
    chunks_waiting: 0,
    chunks_let_go: 0,
    triangles_drawn: 0,
    shadow_chunks_drawn: 0,
    ..SceneReport::default()
  }
}

/// A frame in which only the picture's part ran, with the time given, in nanoseconds. The
/// whole frame took the same.
fn only_picture(time: PassTime) -> FrameTimes {
  let mut times = [PassTime::NotRun; TimedPass::COUNT];

  times[TimedPass::Picture.index()] = time;

  FrameTimes::new(times, time)
}

#[test]
fn the_budget_is_a_frame_at_120_a_second() {
  assert_eq!(
    FrameBudget::built_in_panel().milliseconds().to_bits(),
    (1000.0_f64 / 120.0).to_bits()
  );
}

#[test]
fn a_run_inside_the_budget_reports_that_120_fps_held() {
  let mut record = BenchRecord::default();

  for _ in 0..10 {
    record.frame(0.001, report(1, 40));
    record.whole_frame(0.004);
    record.passes(&[only_picture(PassTime::Nanoseconds(2_500_000.0))]);
  }

  record.timer(0, 1);

  let text = record.report("a test", &asked(120.0), FrameLimit::Work);

  assert_eq!(record.frames(), 10);
  assert_eq!(
    record.frames_past(&FrameBudget::built_in_panel(), FrameLimit::Work),
    0
  );
  assert!(
    text.contains("cpu frame         1.000    1.000    1.000    1.000    1.000   10 samples"),
    "{text}"
  );
  assert!(text.contains("gpu picture       2.500"), "{text}");
  assert!(text.contains("gpu frame         2.500"), "{text}");
  // A part that never ran has no row of zeros.
  assert!(text.contains("gpu bloom     no samples"), "{text}");
  assert!(text.contains("whole frame       4.000"), "{text}");
  assert!(text.contains("whole frame is a test"), "{text}");
  assert!(
    text.contains(
      "gpu timestamps not recorded: 0 of 10 timed parts; frames left untimed: 0; most frames \
       being timed at once: 1"
    ),
    "{text}"
  );
  assert!(text.contains("chunks built on the way: 10, let go: 0; most drawn in a frame: 40"));
  assert!(
    text.contains("120 fps (8.33 ms a frame): held, 0 of 10 whole frames over"),
    "{text}"
  );
}

#[test]
fn slow_frames_and_lost_timestamps_are_counted_and_said_plainly() {
  let mut record = BenchRecord::default();

  record.frame(0.002, report(0, 12));
  record.whole_frame(0.008);
  record.frame(0.003, report(2, 90));
  record.whole_frame(0.0125);
  record.passes(&[
    only_picture(PassTime::NotRecorded),
    only_picture(PassTime::Nanoseconds(1_000_000.0)),
  ]);

  record.timer(3, 6);

  let text = record.report("a test", &asked(120.0), FrameLimit::Work);

  assert_eq!(
    record.frames_past(&FrameBudget::built_in_panel(), FrameLimit::Work),
    1
  );
  assert!(
    text.contains(
      "gpu timestamps not recorded: 1 of 2 timed parts; frames left untimed: 3; most frames \
       being timed at once: 6"
    ),
    "{text}"
  );
  assert!(text.contains("most drawn in a frame: 90"));
  assert!(
    text.contains("NOT held, 1 of 2 whole frames over"),
    "{text}"
  );
}

#[test]
fn a_run_with_no_gpu_times_says_so_instead_of_printing_zeros() {
  let mut record = BenchRecord::default();

  record.frame(0.001, report(0, 1));
  record.whole_frame(0.001);

  let text = record.report("a test", &asked(120.0), FrameLimit::Work);

  assert!(text.contains("gpu frame     no samples"), "{text}");
  // No timer was noted, so the report does not claim that none of its frames went untimed.
  assert!(text.contains("no frame was timed on the GPU"), "{text}");
  assert!(!text.contains("frames left untimed"), "{text}");
}

#[test]
fn a_bench_names_its_line_and_counts_the_frames_over_an_ordinary_display_s_too() {
  let mut record = BenchRecord::default();

  // Ten frames: eight inside the built-in panel's 8.33 ms, one of 12 ms and one of 19.4 ms.
  for whole in [
    0.004, 0.004, 0.004, 0.004, 0.012, 0.004, 0.004, 0.0194, 0.004, 0.004,
  ] {
    record.frame(0.001, report(0, 1));
    record.whole_frame(whole);
  }

  let strict = record.report("a test", &asked(120.0), FrameLimit::Work);

  assert!(
    strict.contains("120 fps (8.33 ms a frame): NOT held, 2 of 10 whole frames over"),
    "{strict}"
  );
  assert!(
    strict.contains("60 fps (16.67 ms a frame): NOT held, 1 of 10 whole frames over"),
    "{strict}"
  );

  // Held to another rate, the line is that rate's and both common rates are counted beside
  // it; at an ordinary display's own rate that rate is said once and the panel's beside it.
  let other = record.report("a test", &asked(75.0), FrameLimit::Work);
  let ordinary = record.report("a test", &asked(60.0), FrameLimit::Work);

  assert!(
    other.contains("\n75 fps (13.33 ms a frame): NOT held, 1 of 10 whole frames over"),
    "{other}"
  );
  assert!(
    other.contains("target: 75 Hz (13.33 ms a frame), from --target-hz"),
    "{other}"
  );
  assert_eq!(other.matches("for comparison, ").count(), 2, "{other}");
  assert_eq!(ordinary.matches("60 fps (").count(), 1, "{ordinary}");
  assert!(
    ordinary.contains("for comparison, 120 fps (8.33 ms a frame): NOT held, 2 of 10"),
    "{ordinary}"
  );

  // In a window the display paces the frames: a little jitter over a refresh is no miss,
  // and the 19.4 ms frame is one at 60 Hz.
  let paced = record.report("a test", &asked(60.0), FrameLimit::Refresh);

  assert!(
    paced
      .contains("60 fps (16.67 ms a frame): NOT held, 1 of 10 whole frames missed their refresh"),
    "{paced}"
  );
}
