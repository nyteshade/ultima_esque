//! What the miller wears and the way the miller faces. Mirrors `MILLER_LOOK` and
//! `MILLER_TURN` in `renderer/chunk-fixture-sites.js`. Where the miller stands is
//! `miller_of`.

use crate::figure_look::{FigureLook, Hat};

/// What the miller wears, floured to the elbows. Same values as `MILLER_LOOK` in
/// chunk-fixture-sites.js: tunic `#e4dfd2`, hose `#8a8378`, cloak `#c9c1ab`.
pub const MILLER_LOOK: FigureLook = FigureLook {
  tunic: [0xe4, 0xdf, 0xd2],
  hose: [0x8a, 0x83, 0x78],
  cloak: [0xc9, 0xc1, 0xab],
  hat: Hat::Cap,
  hair: None,
  skirt: false,
  girth: Some(1.2),
  height: None,
};

/// The way the miller faces, in radians about the vertical. Same value as `MILLER_TURN`
/// in chunk-fixture-sites.js.
pub const MILLER_TURN: f64 = 0.3;
