//! `Math.round`, `Math.min`, `Math.max`, `Math.fround` and `Math.sign`: where a double is
//! rounded, narrowed or picked, and JavaScript treats a tie, a NaN or a zero its own way.

/// The fraction at which `Math.round` goes up instead of down.
const HALF: f64 = 0.5;

/// What `Math.round(x)` gives: the nearest whole number, with a tie going up (toward
/// positive infinity). `f64::round` sends ties away from zero instead, so `-2.5` would
/// become `-3` where JavaScript says `-2`.
pub fn round(x: f64) -> f64 {
  let below = x.floor();
  // `x - below` is exact, so this compares the true fraction. Adding 0.5 and flooring
  // would be wrong for the largest double below 0.5, which rounds up to 1 in the sum.
  let rounded = if x - below >= HALF {
    below + 1.0
  } else {
    below
  };

  // JavaScript keeps the sign of a negative input that rounds to zero: -0.2 gives -0.
  if rounded == 0.0 {
    return 0.0_f64.copysign(x);
  }

  rounded
}

/// What `Math.max(a, b)` gives. Unlike `f64::max`, a NaN on either side gives NaN, and
/// positive zero counts as larger than negative zero.
pub fn max(a: f64, b: f64) -> f64 {
  if a.is_nan() || b.is_nan() {
    return f64::NAN;
  }

  if a == b {
    return if a.is_sign_positive() { a } else { b };
  }

  if a > b { a } else { b }
}

/// What `Math.min(a, b)` gives. Unlike `f64::min`, a NaN on either side gives NaN, and
/// negative zero counts as smaller than positive zero.
pub fn min(a: f64, b: f64) -> f64 {
  if a.is_nan() || b.is_nan() {
    return f64::NAN;
  }

  if a == b {
    return if a.is_sign_negative() { a } else { b };
  }

  if a < b { a } else { b }
}

/// What `Math.fround(x)` gives, and what storing a number in a `Float32Array` keeps:
/// the nearest single-precision float. Out of range becomes an infinity, as in
/// JavaScript. The one place a double becomes an `f32`.
pub fn fround(x: f64) -> f32 {
  #[expect(
    clippy::cast_possible_truncation,
    reason = "rounding to the nearest f32 is the purpose; out of range becomes infinity, as in JS"
  )]
  let narrowed = x as f32;

  narrowed
}

/// What `Math.sign(x)` gives: 1 for a number above zero, -1 for one below, and the
/// number itself for zero, negative zero and NaN. `f64::signum` differs: it answers 1
/// for zero and -1 for negative zero.
pub fn sign(x: f64) -> f64 {
  if x > 0.0 {
    1.0
  } else if x < 0.0 {
    -1.0
  } else {
    x
  }
}
