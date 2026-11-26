//! What stands on every pier. Mirrors `ANGLER_AT`, `ANGLER_LOOK`, `ROD`,
//! `PIER_LANTERN_AT` and `PIER_LANTERN_SIZE` in `renderer/harbour-fittings.js`.
//!
//! Everything on a pier is placed in the pier's own frame, in meters: x across it, y up
//! from mean sea level and z out along it from the shore.

use crate::figure_look::{FigureLook, Hat};
use crate::harbour_site::PIER_LENGTH;

/// Where the angler stands, near the end of the pier. Same values as `ANGLER_AT` in
/// harbour-fittings.js.
pub const ANGLER_AT: [f64; 3] = [-0.55, 0.71, PIER_LENGTH - 0.9];

/// What the angler wears. Same values as `ANGLER_LOOK` in harbour-fittings.js: tunic
/// `#5a6a4a`, hose `#4a3f34`, cloak `#6a5a3a`.
pub const ANGLER_LOOK: FigureLook = FigureLook {
  tunic: [0x5a, 0x6a, 0x4a],
  hose: [0x4a, 0x3f, 0x34],
  cloak: [0x6a, 0x5a, 0x3a],
  hat: Hat::Straw,
  hair: None,
  skirt: false,
  girth: None,
  height: None,
};

/// The angler's rod, in the angler's own frame. Mirrors `ROD` in harbour-fittings.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rod {
  /// Where its middle is held: to the figure's side, up and forward, in meters.
  pub held_at: [f64; 3],
  /// How far it is tipped forward, in radians.
  pub tilt: f64,
  /// Its length, in meters.
  pub length: f64,
  /// The thickness of its tip, as a radius in meters.
  pub tip: f64,
  /// The thickness of its butt, as a radius in meters.
  pub butt: f64,
}

/// Every angler's rod. Same values as `ROD` in harbour-fittings.js.
pub const ROD: Rod = Rod {
  held_at: [0.3, 1.5, 1.0],
  tilt: 1.05,
  length: 2.6,
  tip: 0.012,
  butt: 0.02,
};

/// Where the lantern hangs, on the last post, for boats coming in after dark. Same values
/// as `PIER_LANTERN_AT` in harbour-fittings.js.
pub const PIER_LANTERN_AT: [f64; 3] = [1.05, 1.1, PIER_LENGTH - 0.05];

/// The box the lantern is: across, up and along, in meters. Same values as
/// `PIER_LANTERN_SIZE` in harbour-fittings.js.
pub const PIER_LANTERN_SIZE: [f64; 3] = [0.26, 0.34, 0.26];
