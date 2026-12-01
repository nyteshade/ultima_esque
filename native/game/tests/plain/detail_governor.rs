//! Detail steered by frame time.

use game::{DetailGovernor, FrameBudget};

/// A frame at sixty a second.
const FRAME: f64 = 1.0 / 60.0;

#[test]
fn detail_falls_while_frames_are_over_and_faster_the_further_over_they_are() {
  let budget = FrameBudget::ordinary_display();
  let mut a_little_over = DetailGovernor::new(1.0, DetailGovernor::MOST);
  let mut far_over = a_little_over;

  for _ in 0..60 {
    a_little_over.frame(budget.milliseconds() * 0.9, &budget, FRAME);
    far_over.frame(budget.milliseconds() * 2.0, &budget, FRAME);
  }

  assert!(a_little_over.detail() < 1.0 && a_little_over.detail() > 0.9);
  assert!(
    far_over.detail() < a_little_over.detail() - 0.3,
    "{}",
    far_over.detail()
  );
}

#[test]
fn detail_rises_slowly_while_there_is_room_and_holds_still_in_between() {
  let budget = FrameBudget::ordinary_display();
  let mut governor = DetailGovernor::new(1.0, DetailGovernor::MOST);

  for _ in 0..60 {
    governor.frame(budget.milliseconds() * 0.3, &budget, FRAME);
  }

  // A tenth a second.
  assert!(
    (governor.detail() - 1.105).abs() < 0.01,
    "{}",
    governor.detail()
  );

  let settled = governor.detail();

  // Between the two lines nothing moves: the detail does not hunt.
  for share in [0.66, 0.7, 0.79] {
    governor.frame(budget.milliseconds() * share, &budget, FRAME);
    assert_eq!(governor.detail().to_bits(), settled.to_bits(), "{share}");
  }
}

#[test]
fn detail_stays_within_its_least_and_the_most_it_was_given() {
  let budget = FrameBudget::ordinary_display();
  let mut starved = DetailGovernor::new(1.0, 1.0);
  let mut idle = starved;

  for _ in 0..6_000 {
    starved.frame(budget.milliseconds() * 5.0, &budget, FRAME);
    idle.frame(0.1, &budget, FRAME);
  }

  assert_eq!(starved.detail().to_bits(), DetailGovernor::LEAST.to_bits());
  // Never above the ceiling it was made with.
  assert_eq!(idle.detail().to_bits(), 1.0_f64.to_bits());
  // A start or a ceiling outside the range, or no number, is brought into it.
  assert_eq!(
    DetailGovernor::new(100.0, 100.0).detail().to_bits(),
    DetailGovernor::MOST.to_bits()
  );
  assert_eq!(
    DetailGovernor::new(0.0, 2.0).detail().to_bits(),
    DetailGovernor::LEAST.to_bits()
  );
  assert_eq!(
    DetailGovernor::new(f64::NAN, 2.0).detail().to_bits(),
    1.0_f64.to_bits()
  );
}

#[test]
fn a_frame_with_no_time_or_no_measure_changes_nothing() {
  let budget = FrameBudget::ordinary_display();
  let mut governor = DetailGovernor::new(1.0, DetailGovernor::MOST);

  for (work, seconds) in [
    (f64::NAN, FRAME),
    (40.0, 0.0),
    (40.0, f64::NAN),
    (40.0, -1.0),
  ] {
    governor.frame(work, &budget, seconds);
    assert_eq!(governor.detail().to_bits(), 1.0_f64.to_bits());
  }
}
