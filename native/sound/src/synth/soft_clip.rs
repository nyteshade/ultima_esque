//! The last step before the speakers: no sample may pass full scale.

/// Below this, as a share of full scale, a sample passes unchanged: the soundscape's own
/// loudest moments (thunder close by over a storm) stay under it, so the clip shapes only
/// what would otherwise have been cut off flat.
pub const CLIP_KNEE: f64 = 0.9;

/// Holds a sample within full scale, -1 to 1, without a hard edge. Up to [`CLIP_KNEE`] it
/// passes untouched; above it it bends smoothly toward full scale, along
/// `knee + (1 - knee) * tanh((x - knee) / (1 - knee))`, which leaves the knee at the
/// same slope it came in at and comes to 1 only for the very loudest input (where `tanh`
/// rounds to 1), so it never exceeds it. An infinite sample is full scale. A sample
/// that is not a number (which only a fault could make) is silence, so a fault is never a
/// burst of noise at full scale. Web Audio has no such step: the browser leaves loud
/// sums to the system, which cuts them off flat.
#[must_use]
pub fn soft_clip(sample: f64) -> f64 {
  if sample.is_nan() {
    return 0.0;
  }

  let size = sample.abs();

  if size <= CLIP_KNEE {
    return sample;
  }

  let room = 1.0 - CLIP_KNEE;
  let bent = CLIP_KNEE + room * ((size - CLIP_KNEE) / room).tanh();

  bent.copysign(sample)
}
