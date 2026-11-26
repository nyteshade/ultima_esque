//! `Math.sin`, `Math.cos`, `Math.tan`, `Math.atan2`, `Math.acos`, `Math.pow` and
//! `Math.exp`: the platform's own, which are not promised to match V8's last place.

/// What `Math.sin(x)` gives, to within one unit in the last place.
///
/// This is the platform's sine, not V8's, and neither is correctly rounded: over 200,000
/// drawn angles they differed in the last bit for about one in twenty-three and never
/// by more. A rule that calls this is compared with its fixture by
/// `Fixture::check_close` in `fixture_support`, never bit for bit.
pub fn sin(x: f64) -> f64 {
  x.sin()
}

/// What `Math.cos(x)` gives, to within one unit in the last place. See [`sin`].
pub fn cos(x: f64) -> f64 {
  x.cos()
}

/// What `Math.tan(x)` gives, to within a few units in the last place: the platform's
/// tangent, not V8's. See [`sin`]; compared the same way.
pub fn tan(x: f64) -> f64 {
  x.tan()
}

/// What `Math.atan2(y, x)` gives, to within one unit in the last place: the angle of the
/// point `(x, y)` from the positive x axis, in radians from -pi to pi. The platform's,
/// not V8's. See [`sin`]; compared the same way.
pub fn atan2(y: f64, x: f64) -> f64 {
  y.atan2(x)
}

/// What `Math.acos(x)` gives, to within one unit in the last place: the angle whose cosine
/// is `x`, in radians from 0 to pi, and NaN outside -1 to 1. The platform's, not V8's.
/// See [`sin`]; compared the same way.
pub fn acos(x: f64) -> f64 {
  x.acos()
}

/// What `Math.pow(base, power)` gives, to within one unit in the last place, with
/// JavaScript's two departures from IEEE 754 kept: 1 or -1 to an endless power, and
/// anything to a power that is not a number, are NaN (`f64::powf` answers 1 for
/// `1.powf(NAN)` and for `1.powf(INFINITY)`). Otherwise the platform's. See [`sin`].
pub fn pow(base: f64, power: f64) -> f64 {
  if power.is_nan() || (base.abs() == 1.0 && power.is_infinite()) {
    return f64::NAN;
  }

  base.powf(power)
}

/// What `Math.exp(x)` gives, to within one unit in the last place: the platform's, not
/// V8's. See [`sin`]; compared the same way.
pub fn exp(x: f64) -> f64 {
  x.exp()
}
