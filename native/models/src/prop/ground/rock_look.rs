//! What sets one kind of rock apart from another: `rock_a`, `rock_b`, `boulder_a`.

use crate::prop::PropSize;

use super::stone::StoneLook;
use super::stone_paint::StoneTones;

/// One kind of rock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RockLook {
  /// Its size.
  pub(super) size: PropSize,
  /// Its shape.
  pub(super) stone: StoneLook,
  /// Its colours.
  pub(super) tones: StoneTones,
  /// Radius of what the game's collision takes it for, in metres at scale 1, or `None`
  /// for a rock the avatar walks over. Same values as `GIRTH` in
  /// `renderer/prop-colliders.js`.
  pub(super) girth: Option<f64>,
  /// How many fallen chips lie round it.
  pub(super) chips: usize,
}

/// Moss on the upper faces of a stone: the browser version's menhir lichen `#8f9a6a`
/// deepened toward its shrub green.
const MOSS: [u8; 3] = [0x6f, 0x80, 0x4c];

/// Crusted lichen on a stone's sides. Same value as the lichen in
/// `renderer/models/landmarks/menhir.js`, paled.
const LICHEN: [u8; 3] = [0xa5, 0xa8, 0x8a];

/// A fieldstone: a cobble of granite or gneiss carried and rolled by ice, then turned
/// up by the plough, so its breaks are few and worn well round. Colour of `rock_a` in
/// `renderer/models/props/index.js`, which was 1.2 m across and 0.65 m high. Stones
/// cleared from fields run from a head's size to what two men can roll, 0.1–2 m high;
/// 0.6 m at the catalog's 0.5–2.2 gives 0.3–1.32 m.
pub(super) const ROCK_A: RockLook = RockLook {
  size: PropSize {
    reference_height: 0.6,
    real_range: (0.1, 2.0),
    catalog_scale: (0.5, 2.2),
  },
  stone: StoneLook {
    half_width: 0.6,
    half_depth: 0.52,
    height: 0.6,
    lumpiness: 0.2,
    facets: 9,
    facet_reach: (0.72, 0.95),
    rounding: 0.12,
    bed: 0.5,
    ledge: 0.02,
    cracks: 1,
    grid: 104,
    crack_from: 104,
  },
  tones: StoneTones {
    rock: [0x8d, 0x8a, 0x83],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  girth: None,
  chips: 0,
};

/// A slab: a flag of sandstone or limestone lying on its bed, split along its strata so
/// that its top is flat and its sides are stepped ledges, its breaks square and little
/// worn. Colour and the 1.3 stretch and 0.55 squash of `rock_b` in index.js. A slab
/// lying on its bed stands 0.1–1.5 m; 0.45 m at the catalog's 0.5–2.2 gives 0.22–1.0 m.
pub(super) const ROCK_B: RockLook = RockLook {
  size: PropSize {
    reference_height: 0.45,
    real_range: (0.1, 1.5),
    catalog_scale: (0.5, 2.2),
  },
  stone: StoneLook {
    half_width: 0.88,
    half_depth: 0.62,
    height: 0.45,
    lumpiness: 0.12,
    facets: 12,
    facet_reach: (0.55, 0.85),
    rounding: 0.04,
    bed: 0.28,
    ledge: 0.09,
    cracks: 2,
    grid: 104,
    crack_from: 104,
  },
  tones: StoneTones {
    rock: [0x7c, 0x7a, 0x76],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  girth: None,
  chips: 0,
};

/// A boulder: an erratic left by the ice or fallen from a crag, broken along its joints
/// into great faces whose upper edges have weathered round, cracked through, mossed on
/// top, with chips fallen at its foot. Colour and the 1.15 stretch of `boulder_a` in
/// index.js. The game's collision takes a boulder for a circle of 1.05 m radius, so it
/// is built 2.4 m by 2.1 m, just outside that circle; the browser version drew it 4.4 m
/// across round the same circle, so the avatar could walk a metre into it. A boulder is
/// anything over a quarter of a metre, and glacial erratics commonly stand 0.5–5 m;
/// 1.7 m at the catalog's 0.4–1.8 gives 0.68–3.06 m.
pub(super) const BOULDER_A: RockLook = RockLook {
  size: PropSize {
    reference_height: 1.7,
    real_range: (0.5, 5.0),
    catalog_scale: (0.4, 1.8),
  },
  stone: StoneLook {
    half_width: 1.22,
    half_depth: 1.06,
    height: 1.7,
    lumpiness: 0.16,
    facets: 20,
    facet_reach: (0.6, 0.9),
    rounding: 0.045,
    bed: 0.4,
    ledge: 0.035,
    cracks: 3,
    grid: 136,
    crack_from: 136,
  },
  tones: StoneTones {
    rock: [0x85, 0x7f, 0x76],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  girth: Some(1.05),
  chips: 4,
};
