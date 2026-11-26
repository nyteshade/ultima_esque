//! Which edges of a field tile have a hedge along them. Mirrors `renderer/hedge-rule.js`.

use world::js_number::to_int32;
use world::rng::hash_ints;

/// Salt that makes the gate hash differ from every other use of the tile hash. Same value
/// as the `5501` in hedge-rule.js.
const GATE_SALT: i32 = 5501;

/// One tile in this many, by its hash, is left without hedges for a gate, so no field is
/// shut in. Same value as the `% 3` in hedge-rule.js.
const GATE_EVERY: u32 = 3;

/// Farmland is laid out in plots this many tiles across; a hedge runs along the lines
/// between plots. Same value as the `% 2` in hedge-rule.js.
const PLOT_TILES: f64 = 2.0;

/// Whether a hedge runs along two edges of a tile. The other two edges belong to the
/// tiles east and south of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hedges {
  /// A hedge runs along the tile's west edge.
  pub west: bool,
  /// A hedge runs along the tile's north edge.
  pub north: bool,
}

/// Says which edges of a field tile have a hedge along them.
///
/// A hedge runs along every line between two plots where there is field on both sides,
/// with a gap left about one tile in three for a gate. Both the picture of the hedges
/// and the collision against them ask here.
///
/// `tilled` is true for a tile of farmland; `tx` and `ty` are the tile's column and row.
/// They are doubles, as in the JavaScript: a tile number that is not whole has no hedge,
/// and the gate hash wraps the number to 32 bits as `| 0` does.
pub fn hedges_at(tilled: impl Fn(f64, f64) -> bool, tx: f64, ty: f64) -> Hedges {
  let gate = hash_ints(&[to_int32(tx), to_int32(ty), GATE_SALT]).is_multiple_of(GATE_EVERY);

  if !tilled(tx, ty) || gate {
    return Hedges {
      west: false,
      north: false,
    };
  }

  Hedges {
    west: tx % PLOT_TILES == 0.0 && tilled(tx - 1.0, ty),
    north: ty % PLOT_TILES == 0.0 && tilled(tx, ty - 1.0),
  }
}
