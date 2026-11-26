//! The one place the renderer narrows a double to a single-precision float.

use world::js_number::fround;

/// Rounds a double to the nearest `f32`, as JavaScript does when it stores a number in a
/// `Float32Array` (`Math.fround`). Everything sent to the GPU is `f32`; everything worked out
/// before that is `f64`, as in the JavaScript, and passes through here last.
#[must_use]
pub fn narrow(value: f64) -> f32 {
  fround(value)
}
