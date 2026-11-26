//! How much smoke the chimneys give. Mirrors `smokeStrength` in
//! `renderer/chunk-fixture-sites.js`.

/// How much smoke a banked fire gives, with the household abed, as a share of a lit
/// one's. Same value as `SMOKE_BANKED` in chunk-fixture-sites.js.
const SMOKE_BANKED: f64 = 0.3;

/// How much more a lit fire gives. Same value as `SMOKE_LIT` in chunk-fixture-sites.js.
const SMOKE_LIT: f64 = 0.7;

/// Says how much smoke the chimneys give, as a share of a lit fire's: 0.3 to 1. `abed` is
/// how much of the settlement is abed, 0–1, from `interiors::hours::abed`. With the
/// household abed the fire is banked, and the chimney gives only a wisp.
pub fn smoke_strength(abed: f64) -> f64 {
  SMOKE_BANKED + SMOKE_LIT * (1.0 - abed)
}
