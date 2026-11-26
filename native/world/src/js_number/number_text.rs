//! A number written as `String(x)` and a template string write it.

/// The most digits before the decimal point that JavaScript writes out in full: a number
/// of 10^21 or more is written with an exponent. Same value as the `21` in the
/// specification's `Number::toString`.
const MOST_WHOLE_DIGITS: i32 = 21;

/// The most zeros JavaScript writes between the decimal point and a small number's first
/// digit: a number below 10^-6 is written with an exponent. Same value as the `-6` in
/// `Number::toString`.
const MOST_LEADING_ZEROS: i32 = 6;

/// What `String(x)` and a template string give: the number written as JavaScript writes
/// it. A rule's refusal names the value it was given this way, so that the message reads
/// the same in both languages.
///
/// Rust's own `{}` differs for an endless number (`inf` where JavaScript writes
/// `Infinity`), for negative zero (`-0` where JavaScript writes `0`), and wherever
/// JavaScript turns to an exponent: from 10^21 up (`1e+21`) and below 10^-6 (`1e-7`). The
/// digits themselves are the same in both, the fewest that read back as the same double,
/// and are taken from Rust's `{:e}`.
#[must_use]
pub fn number_text(x: f64) -> String {
  if x.is_nan() {
    return "NaN".to_owned();
  }

  if x == 0.0 {
    return "0".to_owned();
  }

  if x < 0.0 {
    return format!("-{}", number_text(-x));
  }

  if x.is_infinite() {
    return "Infinity".to_owned();
  }

  // `{:e}` writes the fewest digits that give the number back, as `d.ddde<exponent>`.
  let written = format!("{x:e}");
  let (mantissa, exponent) = written.split_once('e').unwrap_or((written.as_str(), "0"));
  let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
  // How many digits there are, and where the decimal point falls among them, counted from
  // the first: `k` and `n` of `Number::toString`.
  let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
  let point = exponent.parse::<i32>().unwrap_or(0).saturating_add(1);

  if count <= point && point <= MOST_WHOLE_DIGITS {
    // A whole number: its digits, then zeros up to the decimal point.
    return format!(
      "{digits}{}",
      "0".repeat(usize::try_from(point - count).unwrap_or(0))
    );
  }

  if 0 < point && point <= MOST_WHOLE_DIGITS {
    let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or(0));

    return format!("{whole}.{fraction}");
  }

  if -MOST_LEADING_ZEROS < point && point <= 0 {
    return format!(
      "0.{}{digits}",
      "0".repeat(usize::try_from(-point).unwrap_or(0))
    );
  }

  // An exponent: one digit, the rest after a point if there are any, and the power of ten
  // with its sign.
  let power = point - 1;
  let sign = if power < 0 { '-' } else { '+' };
  let (first, rest) = digits.split_at(1);

  if rest.is_empty() {
    format!("{first}e{sign}{}", power.abs())
  } else {
    format!("{first}.{rest}e{sign}{}", power.abs())
  }
}
