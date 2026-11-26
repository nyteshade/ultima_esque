//! Choosing one of a list by a random draw.

use world::js_number::element;
use world::rng::Mulberry32;

/// Draws once and picks one of a list of names or colours by it, as
/// `list[Math.floor(rng() * list.length)]` does in the JavaScript. An empty list gives
/// an empty string, where the JavaScript gives `undefined`; no list here is empty.
pub(crate) fn pick(rng: &mut Mulberry32, list: &[&'static str]) -> &'static str {
  element(list, (rng.next_f64() * count(list.len())).floor()).unwrap_or("")
}

/// A list's length as the number JavaScript holds it as.
pub(crate) fn count(length: usize) -> f64 {
  u32::try_from(length).map_or(f64::INFINITY, f64::from)
}
