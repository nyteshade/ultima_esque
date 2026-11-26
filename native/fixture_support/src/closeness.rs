//! The two ways a number in a fixture can agree with a port's answer.

/// How far a port's answer may be from JavaScript's where the rule calls `Math.sin` or
/// `Math.cos`, as a share of the answer, or of 1 for an answer smaller than that.
///
/// V8's sine and cosine and the platform's each differ from the other by at most one
/// unit in the last place of a value no larger than 1: 2^-53 (measured over 400,000
/// calls; see `world::js_number::sin`). The ported rules multiply such a value by no
/// more than 8 (a reach of 6 tiles and a pier of 1.6) and add at most four such terms to
/// a coordinate, and each of those four additions can round the other way: 4 times 8
/// last-place units for the terms and 4 more for the rounding, 36 times 2^-53. The
/// constant is the next power of two above that, 2^-47, about 7 parts in 10^15.
///
/// The rules ported for phase 2 are compared with the same constant, and it was not derived
/// again for them: ground colour (one `Math.pow` or one `Math.sin`, then a few blends that
/// only shrink a difference), daylight, the figure's pose, the camera rig and the walks in
/// which the camera turns. The last three carry a difference from frame to frame, through
/// sums that ease toward a target and so shrink it; all of them hold within the constant
/// over every frame of their fixtures. `Math.atan2`, `Math.pow`, `Math.exp` and `Math.tan`
/// are held to it too, each against its own group in `js-number.json`. A camera's place is
/// compared as what it looks at and the arm from there to the camera, the arm as a share
/// of the larger of 1 and how far along each axis the camera looks, because the share
/// allowed is of the answer, and the arm is taken from a place that was rounded at its
/// own size, which can be far larger than the arm or far smaller.
const TRIG_TOLERANCE: f64 = 1.0 / 140_737_488_355_328.0;

/// Whether two numbers are the same down to the last bit. `0` and `-0` differ; the one
/// exception is NaN, which JavaScript has one of and Rust many, so any NaN matches any.
pub(crate) fn same_bits(a: f64, b: f64) -> bool {
  a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// Whether two numbers agree as closely as sine and cosine allow: the same bits, or no
/// further apart than [`TRIG_TOLERANCE`] of the larger of 1 and the JavaScript answer.
pub(crate) fn within_trig_tolerance(javascript: f64, rust: f64) -> bool {
  let scale = if javascript.abs() > 1.0 {
    javascript.abs()
  } else {
    1.0
  };

  same_bits(javascript, rust) || (javascript - rust).abs() <= TRIG_TOLERANCE * scale
}
