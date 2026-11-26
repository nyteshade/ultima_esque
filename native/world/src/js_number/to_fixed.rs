//! A number written as `Number.prototype.toFixed` writes it.

use super::number_text::number_text;

/// From this size up JavaScript's `toFixed` gives up on fixed digits and writes the
/// number as `String` does. Same value as the `10^21` in the specification's
/// `Number.prototype.toFixed`.
const TOO_LARGE: f64 = 1e21;

/// Digits after the decimal point that write any double out in full: its smallest
/// part is 2 to the power -1074, which takes that many decimal places.
const EVERY_DIGIT: usize = 1074;

/// What `x.toFixed(digits)` gives: the number written with exactly `digits` digits
/// after the decimal point, rounded to the nearest and, exactly half way, away from
/// zero.
///
/// Rust's own `{:.1}` differs at the half-way cases, which it rounds to the even digit
/// (`0.25` becomes `0.2` where JavaScript writes `0.3`, and `2.5` with no digits
/// becomes `2` where JavaScript writes `3`), in writing `inf` and `-0`, and above
/// 10^21, where JavaScript turns to an exponent. A number below zero that rounds to
/// zero keeps its sign, as in JavaScript (`-0.0`); negative zero itself does not.
pub fn to_fixed(x: f64, digits: usize) -> String {
  if x.is_nan() || x.abs() >= TOO_LARGE {
    return number_text(x);
  }

  // Every digit of the number as it really is, so that half way is known exactly.
  let exact = format!("{:.*}", EVERY_DIGIT, x.abs());
  let (whole, fraction) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
  let kept = fraction.get(..digits).unwrap_or(fraction);
  let up = fraction
    .as_bytes()
    .get(digits)
    .is_some_and(|next| *next >= b'5');
  let mut written: Vec<u8> = whole.bytes().chain(kept.bytes()).collect();

  if up {
    let mut carried = true;

    for digit in written.iter_mut().rev() {
      if *digit == b'9' {
        *digit = b'0';
      } else {
        *digit += 1;
        carried = false;

        break;
      }
    }

    if carried {
      written.insert(0, b'1');
    }
  }

  let point = written.len() - kept.len();
  let text: String = written.into_iter().map(char::from).collect();
  let (whole, fraction) = text.split_at(point);
  let sign = if x < 0.0 { "-" } else { "" };

  if digits == 0 {
    format!("{sign}{whole}")
  } else {
    format!("{sign}{whole}.{fraction:0<digits$}")
  }
}
