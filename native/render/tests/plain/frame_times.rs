//! The parts of a frame that are timed, and one frame's times.

use render::{FrameTimes, PassTime, TimedPass};

#[test]
fn every_part_has_its_own_place_and_name_in_the_order_a_frame_runs_them() {
  let names: Vec<&str> = TimedPass::ALL.into_iter().map(TimedPass::name).collect();

  assert_eq!(
    names,
    [
      "shadow0",
      "shadow1",
      "shadow2",
      "shadow3",
      "cull",
      "picture",
      "occlusion",
      "depths",
      "bloom",
      "output"
    ]
  );
  assert_eq!(TimedPass::ALL.len(), TimedPass::COUNT);

  for (place, pass) in TimedPass::ALL.into_iter().enumerate() {
    assert_eq!(pass.index(), place, "{pass:?}");
  }
}

#[test]
fn a_frames_times_are_read_part_by_part_and_its_whole_is_not_their_sum() {
  let mut times = [PassTime::NotRun; TimedPass::COUNT];

  times[TimedPass::Picture.index()] = PassTime::Nanoseconds(900.0);
  times[TimedPass::Output.index()] = PassTime::Nanoseconds(800.0);

  // The two overlapped: the frame took less than their sum.
  let frame = FrameTimes::new(times, PassTime::Nanoseconds(1200.0));

  assert_eq!(frame.of(TimedPass::Picture), PassTime::Nanoseconds(900.0));
  assert_eq!(frame.of(TimedPass::Output), PassTime::Nanoseconds(800.0));
  assert_eq!(frame.of(TimedPass::Bloom), PassTime::NotRun);
  assert_eq!(frame.whole(), PassTime::Nanoseconds(1200.0));
}

#[test]
fn a_frame_knows_when_the_gpu_began_and_ended_it_only_when_it_was_told() {
  let frame = FrameTimes::new(
    [PassTime::NotRun; TimedPass::COUNT],
    PassTime::Nanoseconds(1200.0),
  );

  assert_eq!(frame.span(), None);
  assert_eq!(
    frame.spanning(5000.0, 6200.0).span(),
    Some((5000.0, 6200.0))
  );
  // Knowing the span changes nothing else about the frame.
  assert_eq!(
    frame.spanning(5000.0, 6200.0).whole(),
    PassTime::Nanoseconds(1200.0)
  );
}
