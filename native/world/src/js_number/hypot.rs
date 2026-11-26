//! `Math.hypot` of two and of three sides, by V8's own steps.

/// What `Math.hypot(a, b)` gives: the length of the long side of a right triangle.
///
/// `f64::hypot` rounds differently from V8 in about a third of cases, so this repeats
/// V8's own steps: scale both sides by the longer, add the squares, take the root and
/// scale back. V8 adds the squares with a running correction (Kahan summation), which
/// changes nothing when there are only two of them, so it is left out. An endless side
/// gives infinity even when the other is NaN.
pub fn hypot(a: f64, b: f64) -> f64 {
  let (a, b) = (a.abs(), b.abs());

  if a.is_infinite() || b.is_infinite() {
    return f64::INFINITY;
  }

  if a.is_nan() || b.is_nan() {
    return f64::NAN;
  }

  let longest = if a > b { a } else { b };

  if longest == 0.0 {
    return 0.0;
  }

  let across = a / longest;
  let along = b / longest;

  (across * across + along * along).sqrt() * longest
}

/// What `Math.hypot(a, b, c)` gives: the length of a vector of three parts.
///
/// The same steps as [`hypot`], with the running correction V8 adds the squares with
/// (Kahan summation) kept: with three squares it changes the last place of the sum.
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
  let sides = [a.abs(), b.abs(), c.abs()];

  if sides.iter().any(|side| side.is_infinite()) {
    return f64::INFINITY;
  }

  if sides.iter().any(|side| side.is_nan()) {
    return f64::NAN;
  }

  let longest = sides.iter().fold(
    0.0,
    |longest: f64, side| if *side > longest { *side } else { longest },
  );

  if longest == 0.0 {
    return 0.0;
  }

  let (mut sum, mut compensation) = (0.0, 0.0);

  for side in sides {
    let share = side / longest;
    let summand = share * share - compensation;
    let preliminary = sum + summand;

    compensation = (preliminary - sum) - summand;
    sum = preliminary;
  }

  sum.sqrt() * longest
}
