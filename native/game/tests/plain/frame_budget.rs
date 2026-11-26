//! The time a frame has, from a display's refresh rate.

use game::FrameBudget;

#[test]
fn a_refresh_rate_gives_the_time_a_frame_has() {
  let rate = |hertz: f64| FrameBudget::at(hertz).unwrap();

  assert_eq!(rate(60.0).hertz().to_bits(), 60.0_f64.to_bits());
  assert!((rate(60.0).milliseconds() - 16.666_666_666_666_668).abs() < 1e-12);
  assert!((rate(120.0).milliseconds() - 8.333_333_333_333_334).abs() < 1e-12);
  assert!((rate(59.94).milliseconds() - 1000.0 / 59.94).abs() < 1e-12);
}

#[test]
fn a_rate_no_display_has_gives_no_budget() {
  for rate in [0.0, -60.0, f64::NAN, f64::INFINITY] {
    assert_eq!(FrameBudget::at(rate), None, "{rate}");
  }

  assert_eq!(
    FrameBudget::at(144.0).map(|budget| budget.hertz()),
    Some(144.0)
  );
}

#[test]
fn a_bench_s_line_is_strict_and_a_window_s_allows_for_jitter_but_not_a_missed_refresh() {
  let budget = FrameBudget::ordinary_display();

  // A bench: anything over the budget is over.
  assert!(!budget.is_over(16.6));
  assert!(budget.is_over(16.7));
  // A window with vsync: the jitter of a steady second (up to 17.22 ms was measured) is
  // still on its refresh; the 19.4 ms frame of a forty-second run was a stutter that the
  // mean does not show, and so is anything longer.
  assert!(!budget.missed_refresh(16.9));
  assert!(!budget.missed_refresh(17.22));
  assert!(budget.missed_refresh(19.4));
  assert!(budget.missed_refresh(33.3));
  // At 120 Hz a frame has half as long: 9.5 ms is late there and on time at 60.
  assert!(FrameBudget::built_in_panel().missed_refresh(9.5) && !budget.missed_refresh(9.5));
}
