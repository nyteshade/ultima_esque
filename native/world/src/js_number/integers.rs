//! JavaScript's conversions to 32-bit integers: `x | 0`, `x >>> 0` and `Math.imul`.

/// 2 to the power 32: how many values a 32-bit integer holds. JavaScript's integer
/// conversions wrap by this, and the hash and the generator divide by it to get `[0, 1)`.
pub const TWO_POW_32: f64 = 4_294_967_296.0;

/// What `x >>> 0` gives: the whole part of `x`, wrapped into an unsigned 32-bit integer.
/// Anything that is not finite becomes 0. A plain `x as u32` would saturate instead.
pub fn to_uint32(x: f64) -> u32 {
  if !x.is_finite() {
    return 0;
  }

  // Both steps are exact: `trunc` drops the fraction, and the remainder of a double by a
  // power of two is always a double. `rem_euclid` leaves a whole number in `[0, 2^32)`.
  let wrapped = x.trunc().rem_euclid(TWO_POW_32);

  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "wrapped is a whole number in [0, 2^32), which u32 holds exactly"
  )]
  let bits = wrapped as u32;

  bits
}

/// What `x | 0` gives: the same 32 bits as [`to_uint32`], read as a signed integer.
/// A plain `x as i32` would saturate instead (`3e9` must become `-1294967296`).
pub fn to_int32(x: f64) -> i32 {
  to_uint32(x).cast_signed()
}

/// What `Math.imul(a, b)` gives: the low 32 bits of the product. Those bits are the same
/// whether the operands are read as signed or unsigned, so the ports keep them unsigned
/// and shift with `>>`, which on `u32` is JavaScript's `>>>`.
pub fn imul(a: u32, b: u32) -> u32 {
  a.wrapping_mul(b)
}
