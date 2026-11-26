//! JavaScript's own number behaviour, where a plain Rust translation gives a different
//! answer: `x | 0`, `x >>> 0`, `Math.imul`, `Math.round`, `Math.min`, `Math.max`,
//! `Math.fround`, `Math.sign`, `Math.hypot` of two and of three sides, `Math.sin`,
//! `Math.cos`, `Math.tan`, `Math.atan2`, `Math.acos`, `Math.pow`, `Math.exp`, reading an
//! array element by a number, and a number written out as text, by `String` and by
//! `toFixed`.
//!
//! Each translation is written here once and called from here; no port retypes one.
//! Checked against `native/fixtures/js-number.json`. All match JavaScript bit for bit
//! except [`sin`], [`cos`], [`tan`], [`atan2`], [`acos`], [`pow`] and [`exp`], which are the
//! platform's own and say how far off they can be.
//!
//! One file per group of translations:
//! - `integers.rs`: `x | 0`, `x >>> 0`, `Math.imul`.
//! - `rounding.rs`: `Math.round`, `Math.min`, `Math.max`, `Math.fround`, `Math.sign`.
//! - `element.rs`: `array[index]`.
//! - `hypot.rs`: `Math.hypot` of two and of three sides.
//! - `transcendental.rs`: `Math.sin`, `Math.cos`, `Math.tan`, `Math.atan2`, `Math.acos`,
//!   `Math.pow`, `Math.exp`.
//! - `number_text.rs`: `String(x)`.
//! - `to_fixed.rs`: `x.toFixed(digits)`.

mod element;
mod hypot;
mod integers;
mod number_text;
mod rounding;
mod to_fixed;
mod transcendental;

pub use element::element;
pub use hypot::{hypot, hypot3};
pub use integers::{TWO_POW_32, imul, to_int32, to_uint32};
pub use number_text::number_text;
pub use rounding::{fround, max, min, round, sign};
pub use to_fixed::to_fixed;
pub use transcendental::{acos, atan2, cos, exp, pow, sin, tan};
