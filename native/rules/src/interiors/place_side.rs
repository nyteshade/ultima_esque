//! How long a side of a place may be. Mirrors `renderer/interiors/place-side.js`.
//!
//! Everything that is counted along a side (windows, beams, teeth of a parapet,
//! flagstones) asks here first, so a side that is no length is refused once, in words,
//! instead of being counted along without end.

use crate::rules_error::RulesError;

/// The longest side a place or a thing in it may have, in meters. The largest place
/// planned is the town, 130 m across, and nothing in a place is longer than its wall;
/// 1000 m is over seven times that, a hundred of Meridian's 10 m tiles, and no place one
/// walks into is that large. A side beyond it is a mistake in a plan, and what is counted
/// along a side is at most this over the count's spacing. Same value as `LONGEST_SIDE`
/// in place-side.js.
pub const LONGEST_SIDE: f64 = 1000.0;

/// Says how long a side of a place is, in meters, refusing what is not a length. `what`
/// says what the side is, for the refusal: `A room's depth`. A side of zero or less is a
/// length nothing fits along, which the rule that counts decides.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when the side is not a finite number or is over
/// [`LONGEST_SIDE`], in the words `placeSide` throws a `RangeError` with.
pub fn place_side(side: f64, what: &'static str) -> Result<f64, RulesError> {
  if !side.is_finite() || side > LONGEST_SIDE {
    return Err(RulesError::NoSuchSide { what, side });
  }

  Ok(side)
}
