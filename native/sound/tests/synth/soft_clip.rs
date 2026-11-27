//! The last step before the speakers never passes full scale and leaves quiet sound alone.

use sound::{CLIP_KNEE, soft_clip};

#[test]
fn no_input_comes_out_past_full_scale() {
  let mut checked = 0;
  let mut input = 1e-6;

  while input < 1e12 {
    for signed in [input, -input] {
      let out = soft_clip(signed);

      assert!(out.abs() <= 1.0, "{signed} came out as {out}");
      assert_eq!(out.signum(), signed.signum());
      checked += 1;
    }

    input *= 1.01;
  }

  for extreme in [f64::INFINITY, f64::NEG_INFINITY, f64::MAX, -f64::MAX] {
    assert!(soft_clip(extreme).abs() <= 1.0);
  }

  assert!(checked > 5000, "{checked} inputs");
}

#[test]
fn sound_below_the_knee_passes_unchanged_and_silence_stays_silent() {
  for input in [0.0, -0.0, 0.1, -0.5, CLIP_KNEE, -CLIP_KNEE] {
    assert_eq!(soft_clip(input).to_bits(), input.to_bits());
  }

  assert_eq!(soft_clip(f64::NAN), 0.0);
}

#[test]
fn the_bend_is_smooth_and_keeps_rising() {
  let mut last = soft_clip(CLIP_KNEE);

  for step in 1..1000 {
    let out = soft_clip(CLIP_KNEE + f64::from(step) * 0.001);

    assert!(out >= last, "falls at step {step}");
    last = out;
  }

  // Just past the knee the slope is still 1.
  let slope = (soft_clip(CLIP_KNEE + 1e-6) - soft_clip(CLIP_KNEE)) / 1e-6;

  assert!((slope - 1.0).abs() < 1e-4, "slope {slope}");
}
