//! Mean, median, percentiles and worst.

use game::FrameStats;

#[test]
fn no_samples_have_no_figures() {
  assert_eq!(FrameStats::of(&[]), None);
}

#[test]
fn one_sample_is_every_figure() {
  let stats = FrameStats::of(&[4.5]).unwrap();

  assert_eq!(stats.count, 1);

  for figure in [stats.mean, stats.median, stats.p95, stats.p99, stats.worst] {
    assert_eq!(figure.to_bits(), 4.5_f64.to_bits());
  }
}

#[test]
fn percentiles_of_one_to_a_hundred_are_the_ranks_themselves() {
  // 1 to 100 in a scrambled order: 37 is coprime to 100, so every value appears once.
  let samples: Vec<f64> = (0..100_u32)
    .map(|step| f64::from(step * 37 % 100 + 1))
    .collect();
  let stats = FrameStats::of(&samples).unwrap();

  assert_eq!(stats.count, 100);
  assert_eq!(stats.mean.to_bits(), 50.5_f64.to_bits());
  assert_eq!(stats.median.to_bits(), 50.0_f64.to_bits());
  assert_eq!(stats.p95.to_bits(), 95.0_f64.to_bits());
  assert_eq!(stats.p99.to_bits(), 99.0_f64.to_bits());
  assert_eq!(stats.worst.to_bits(), 100.0_f64.to_bits());
}

#[test]
fn a_percentile_is_always_one_of_the_samples_and_one_slow_frame_is_the_worst() {
  let mut samples = vec![2.0; 199];

  samples.push(40.0);

  let stats = FrameStats::of(&samples).unwrap();

  // 1 slow frame in 200 is the top half percent: above p99, so only the worst shows it.
  assert_eq!(stats.median.to_bits(), 2.0_f64.to_bits());
  assert_eq!(stats.p99.to_bits(), 2.0_f64.to_bits());
  assert_eq!(stats.worst.to_bits(), 40.0_f64.to_bits());
  assert_eq!(
    stats.mean.to_bits(),
    ((199.0 * 2.0 + 40.0) / 200.0_f64).to_bits()
  );

  let few = FrameStats::of(&[3.0, 1.0, 2.0]).unwrap();

  // With three samples the 95th and 99th percentiles are both the largest.
  assert_eq!(few.median.to_bits(), 2.0_f64.to_bits());
  assert_eq!(few.p95.to_bits(), 3.0_f64.to_bits());
  assert_eq!(few.p99.to_bits(), 3.0_f64.to_bits());
}
