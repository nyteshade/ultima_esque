//! The frame time shown and logged.

use game::{FrameBudget, FrameMeter, FrameSummary};

/// How far a mean of a few hundred equal times may be from that time, in milliseconds.
const MEAN_TOLERANCE: f64 = 1e-9;

#[test]
fn a_summary_comes_once_a_second_with_the_mean_and_the_worst_frame() {
  let mut meter = FrameMeter::default();
  let mut summaries = Vec::new();
  let budget = FrameBudget::built_in_panel();

  // 250 frames of 8 ms with one of 20 ms among them: two seconds and a little.
  for frame in 0..250 {
    let seconds = if frame == 30 { 0.020 } else { 0.008 };

    summaries.extend(meter.frame(seconds, &budget));
  }

  assert_eq!(summaries.len(), 2);
  // The first second fills after 124 frames: 123 of 8 ms and the one of 20 ms.
  assert_eq!(summaries[0].frames, 124);
  assert!((summaries[0].worst_milliseconds - 20.0).abs() < MEAN_TOLERANCE);
  assert!((summaries[0].mean_milliseconds - 1004.0 / 124.0).abs() < MEAN_TOLERANCE);
  // The one long frame lasted more than two refreshes of the built-in panel: it missed.
  assert_eq!((summaries[0].missed, summaries[1].missed), (1, 0));
  assert_eq!(summaries[0].target_hertz.to_bits(), 120.0_f64.to_bits());
  assert_eq!(summaries[1].frames, 125);
  assert!((summaries[1].mean_milliseconds - 8.0).abs() < MEAN_TOLERANCE);
  assert!((summaries[1].worst_milliseconds - 8.0).abs() < MEAN_TOLERANCE);
  assert!((summaries[1].frames_per_second() - 125.0).abs() < MEAN_TOLERANCE);
}

#[test]
fn the_overlay_shows_milliseconds_to_two_places_and_whole_frames_a_second() {
  let summary = FrameSummary {
    frames: 120,
    mean_milliseconds: 1000.0 / 120.0,
    worst_milliseconds: 9.0,
    target_hertz: 120.0,
    missed: 0,
  };

  // Digits, points and spaces only, which is all the overlay draws.
  assert_eq!(
    summary.overlay_lines(),
    ["8.33".to_owned(), "120".to_owned(), "120 0 9.0".to_owned()]
  );
  assert_eq!(
    summary.log_line(),
    "frame 8.33 ms mean, 9.00 ms worst, 120 fps over 120 frames; target 120 Hz (8.33 ms): 0 missed"
  );
}

#[test]
fn steadiness_is_counted_against_the_monitor_s_own_rate_not_a_fixed_one() {
  // A second of frames on a 60 Hz display with one that lasted two refreshes: the mean is
  // all but on target and the stutter shows only in the count and the worst frame.
  let budget = FrameBudget::ordinary_display();
  let mut meter = FrameMeter::default();
  let mut summary = None;

  for frame in 0..80 {
    let seconds = if frame == 20 { 2.0 / 60.0 } else { 1.0 / 60.0 };

    summary = summary.or(meter.frame(seconds, &budget));
  }

  let summary = summary.unwrap();

  assert_eq!(summary.missed, 1);
  assert_eq!(summary.target_hertz.to_bits(), 60.0_f64.to_bits());
  assert!((summary.worst_milliseconds - 33.333).abs() < 0.001);
  assert!(summary.mean_milliseconds < 17.0);
  // Held to the built-in panel's rate instead, every one of those frames is two refreshes.
  let mut strict = FrameMeter::default();
  let fast = FrameBudget::built_in_panel();
  let strictly = (0..80)
    .find_map(|_| strict.frame(1.0 / 60.0, &fast))
    .unwrap();

  assert_eq!(strictly.missed, strictly.frames);
}
