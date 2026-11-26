//! Rocks and boulders: `rock_a`, `rock_b` and `boulder_a`.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::model::{Collider, Model};
use crate::prop::{Prop, PropSize};

use super::dice::Dice;
use super::parts::Parts;
use super::stone::{StoneLook, stone};
use super::stone_paint::{StoneTones, paint_stone};

/// What sets one kind of rock apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RockLook {
  /// Its size.
  pub(super) size: PropSize,
  /// Its shape.
  stone: StoneLook,
  /// Its colours.
  tones: StoneTones,
  /// How many times its ball is cut up close: 3 gives 1,280 triangles, 4 gives 5,120.
  cuts: u32,
  /// Radius of what the game's collision takes it for, in metres at scale 1, or `None`
  /// for a rock the avatar walks over. Same values as `GIRTH` in
  /// `renderer/prop-colliders.js`.
  girth: Option<f64>,
  /// How many fallen chips lie round it.
  chips: usize,
}

/// Moss on the upper faces of a stone: the browser version's menhir lichen `#8f9a6a`
/// deepened toward its shrub green.
const MOSS: [u8; 3] = [0x6f, 0x80, 0x4c];

/// Crusted lichen on a stone's sides. Same value as the lichen in
/// `renderer/models/landmarks/menhir.js`, paled.
const LICHEN: [u8; 3] = [0xa5, 0xa8, 0x8a];

/// A fieldstone. Colour of `rock_a` in `renderer/models/props/index.js`, which was 1.2 m
/// across and 0.65 m high. Stones cleared from fields run from a head's size to what two
/// men can roll, 0.1–2 m high; 0.6 m at the catalog's 0.5–2.2 gives 0.3–1.32 m.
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
    lumpiness: 0.22,
    facets: 6,
    ledge: 0.05,
    cracks: 0,
  },
  tones: StoneTones {
    rock: [0x8d, 0x8a, 0x83],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  cuts: 3,
  girth: None,
  chips: 0,
};

/// A low slab of a rock. Colour and the 1.3 stretch and 0.55 squash of `rock_b` in
/// index.js. A slab lying on its bed stands 0.1–1.5 m; 0.45 m at the catalog's 0.5–2.2
/// gives 0.22–1.0 m.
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
    lumpiness: 0.18,
    facets: 7,
    ledge: 0.08,
    cracks: 0,
  },
  tones: StoneTones {
    rock: [0x7c, 0x7a, 0x76],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  cuts: 3,
  girth: None,
  chips: 0,
};

/// A boulder. Colour and the 1.15 stretch of `boulder_a` in index.js. The game's
/// collision takes a boulder for a circle of 1.05 m radius, so it is built 2.4 m by
/// 2.1 m, just outside that circle; the browser version drew it 4.4 m across round the
/// same circle, so the avatar could walk a metre into it. A boulder is anything over a
/// quarter of a metre, and glacial erratics commonly stand 0.5–5 m; 1.7 m at the
/// catalog's 0.4–1.8 gives 0.68–3.06 m.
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
    lumpiness: 0.28,
    facets: 9,
    ledge: 0.06,
    cracks: 0,
  },
  tones: StoneTones {
    rock: [0x85, 0x7f, 0x76],
    moss: Some(MOSS),
    lichen: Some(LICHEN),
  },
  cuts: 4,
  girth: Some(1.05),
  chips: 3,
};

/// Height of the largest chip fallen from a boulder, as a share of the boulder's.
const CHIP_SHARE: f64 = 0.16;

/// The smallest chip, as a share of the largest.
const SMALLEST_CHIP: f64 = 0.5;

/// How far out a chip lies, as a multiple of the boulder's half width: at its foot or a
/// step away.
const CHIP_REACH: (f64, f64) = (1.0, 1.35);

/// How many times a chip's ball is cut: 80 triangles is enough for a stone a hand high.
const CHIP_CUTS: u32 = 1;

/// How much one rock's size differs from another's, as a share either way. Small,
/// because a prop record's own scale already varies it widely.
const SIZE_SPREAD: f64 = 0.06;

/// Sets a rock's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 503;

/// A rock: a faceted, bedded stone, with the chips that have fallen from it if it is a
/// boulder.
pub(super) fn rock(look: &RockLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - SIZE_SPREAD, 1.0 + SIZE_SPREAD);
  let cuts = if detail.lod == Lod::Horizon {
    0
  } else {
    detail.cuts(look.cuts)
  };
  let shaped = stone(
    &StoneLook {
      height,
      ..look.stone
    },
    cuts,
    &mut dice,
  );

  paint_stone(&mut parts, &shaped, &look.tones, &mut dice);

  // The chips draw from their own run, so every level of detail has the same boulder.
  let mut scatter = Dice::new(prop.seed(), SALT + 1);

  for _ in 0..look.chips {
    let turn = scatter.angle();
    let size = height * CHIP_SHARE * scatter.between(SMALLEST_CHIP, 1.0);
    let reach = look.stone.half_width * scatter.between(CHIP_REACH.0, CHIP_REACH.1);
    let chip = stone(
      &StoneLook {
        half_width: size,
        half_depth: size * scatter.between(SMALLEST_CHIP, 1.0),
        height: size,
        cracks: 0,
        ..look.stone
      },
      CHIP_CUTS,
      &mut scatter,
    );

    if detail.shows(size) && detail.is_near() {
      let at = Vec3::new(turn.cos() * reach, 0.0, turn.sin() * reach);
      let moved = super::stone::Stone {
        shape: chip.shape.moved(at),
        ..chip
      };

      paint_stone(&mut parts, &moved, &look.tones, &mut scatter);
    }
  }

  let mut model = parts.built(height);

  if let Some(girth) = look.girth {
    model
      .colliders
      .push(Collider::round(0.0, 0.0, girth, height));
  }

  model
}
