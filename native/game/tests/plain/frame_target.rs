//! Which rate a run is held to: `--target-hz`, else the monitor, else the named fallback.

use game::{Display, FrameBudget, FrameTarget, TargetSource};

#[test]
fn a_rate_that_was_asked_for_beats_the_monitor_s() {
  for display in [Display::Main, Display::OfTheWindow] {
    let target = FrameTarget::choose(Some(75.0), Some(60_000), display);

    assert_eq!(target.source, TargetSource::Asked);
    assert_eq!(target.budget.hertz().to_bits(), 75.0_f64.to_bits());
    assert_eq!(
      target.describe(),
      "75 Hz (13.33 ms a frame), from --target-hz"
    );
  }
}

#[test]
fn the_monitor_s_rate_is_the_default_in_the_window_and_in_a_bench_with_none() {
  // winit reports thousandths of a hertz.
  let window = FrameTarget::choose(None, Some(60_000), Display::OfTheWindow);
  let bench = FrameTarget::choose(None, Some(120_000), Display::Main);
  let film = FrameTarget::choose(None, Some(59_940), Display::Main);

  assert_eq!(window.source, TargetSource::Monitor(Display::OfTheWindow));
  assert_eq!(window.budget, FrameBudget::ordinary_display());
  assert_eq!(
    window.describe(),
    "60 Hz (16.67 ms a frame), from the monitor the window is on"
  );
  assert_eq!(bench.source, TargetSource::Monitor(Display::Main));
  assert_eq!(
    bench.describe(),
    "120 Hz (8.33 ms a frame), from the main display"
  );
  assert_eq!(
    film.describe(),
    "59.94 Hz (16.68 ms a frame), from the main display"
  );
}

#[test]
fn a_display_that_cannot_be_read_falls_back_to_the_named_rate_and_says_so() {
  for unknown in [None, Some(0)] {
    let target = FrameTarget::choose(None, unknown, Display::Main);

    assert_eq!(target.source, TargetSource::Fallback(Display::Main));
    assert_eq!(
      target.budget.hertz().to_bits(),
      FrameTarget::FALLBACK_HERTZ.to_bits()
    );
    assert_eq!(
      target.describe(),
      "120 Hz (8.33 ms a frame), the fallback, since the main display did not say its refresh \
       rate"
    );
  }
}

#[test]
fn a_rate_no_display_has_is_not_taken_from_the_command_line_either() {
  // The options refuse such a rate before it gets here; if one did, the monitor answers.
  for unusable in [0.0, -60.0, f64::NAN, f64::INFINITY] {
    let target = FrameTarget::choose(Some(unusable), Some(60_000), Display::OfTheWindow);

    assert_eq!(target.source, TargetSource::Monitor(Display::OfTheWindow));
  }
}
