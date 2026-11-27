//! Where a sound is put between the ears.

use std::f64::consts::FRAC_PI_2;

/// How much of a one-channel sound goes to the left and to the right ear when it is put
/// at `pan`, -1 (left) to 1 (right): Web Audio's `StereoPannerNode` for a mono input,
/// which puts `x = (pan + 1) / 2` on a quarter circle so that the power stays the same
/// wherever the sound is: left `cos(x * pi/2)`, right `sin(x * pi/2)`. A pan outside -1 to
/// 1 is held to it, as Web Audio clamps it; one that is not a number is the middle.
#[must_use]
pub fn stereo_pan(pan: f64) -> [f64; 2] {
  let pan = if pan.is_nan() {
    0.0
  } else {
    pan.clamp(-1.0, 1.0)
  };
  let x = f64::midpoint(pan, 1.0);
  let (right, left) = (x * FRAC_PI_2).sin_cos();

  [left, right]
}
