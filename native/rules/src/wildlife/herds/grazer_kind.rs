//! What grazes on each kind of ground.

/// The look of one kind of grazing animal: `GRAZERS` in herd-range.js holds one for each
/// ground that has herds. `grazer.js` builds the animal from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrazerKind {
  /// Colour of its coat, as red, green and blue bytes.
  pub coat: [u8; 3],
  /// Colour of its belly.
  pub belly: [u8; 3],
  /// Its size, as a share of a cow's.
  pub size: f64,
  /// True for short horns.
  pub horns: bool,
  /// True for a stag's antlers.
  pub antlers: bool,
  /// True for a camel's hump and long neck.
  pub hump: bool,
}

/// What grazes on each kind of ground, by the terrain's catalog ID: deer on meadow, sheep
/// on heath and downs, antelope on savanna, reindeer on tundra, red deer in forest, elk in
/// taiga and camels in desert. Ground not listed has no herds. Same values, in the same
/// order, as `GRAZERS` in herd-range.js.
pub const GRAZERS: [(&str, GrazerKind); 8] = [
  (
    "grass",
    GrazerKind {
      coat: [0x8a, 0x6a, 0x4a],
      belly: [0xc9, 0xb7, 0x9a],
      size: 1.0,
      horns: true,
      antlers: false,
      hump: false,
    },
  ),
  (
    "scrub",
    GrazerKind {
      coat: [0xd9, 0xd4, 0xc6],
      belly: [0xef, 0xea, 0xdf],
      size: 0.72,
      horns: false,
      antlers: false,
      hump: false,
    },
  ),
  (
    "savanna",
    GrazerKind {
      coat: [0xb0, 0x8a, 0x55],
      belly: [0xe0, 0xcf, 0xa8],
      size: 1.05,
      horns: true,
      antlers: false,
      hump: false,
    },
  ),
  (
    "tundra",
    GrazerKind {
      coat: [0x6f, 0x65, 0x58],
      belly: [0xb8, 0xb0, 0xa2],
      size: 1.15,
      horns: true,
      antlers: false,
      hump: false,
    },
  ),
  (
    "hills",
    GrazerKind {
      coat: [0xcf, 0xc9, 0xbb],
      belly: [0xe8, 0xe3, 0xd8],
      size: 0.7,
      horns: false,
      antlers: false,
      hump: false,
    },
  ),
  (
    "forest",
    GrazerKind {
      coat: [0x8a, 0x5a, 0x3a],
      belly: [0xd9, 0xc9, 0xa8],
      size: 0.92,
      horns: false,
      antlers: true,
      hump: false,
    },
  ),
  (
    "taiga",
    GrazerKind {
      coat: [0x5a, 0x4a, 0x3c],
      belly: [0x8a, 0x7a, 0x66],
      size: 1.25,
      horns: false,
      antlers: true,
      hump: false,
    },
  ),
  (
    "desert",
    GrazerKind {
      coat: [0xc9, 0xa5, 0x6a],
      belly: [0xdc, 0xc0, 0x8a],
      size: 1.45,
      horns: false,
      antlers: false,
      hump: true,
    },
  ),
];

/// What grazes on the terrain with this catalog ID: the ID as [`GRAZERS`] spells it and
/// the animal's look, or nothing for ground that has no herds. Mirrors
/// `own(GRAZERS, ground)`.
#[must_use]
pub fn grazer_kind(ground: &str) -> Option<(&'static str, &'static GrazerKind)> {
  GRAZERS
    .iter()
    .find(|(id, _)| *id == ground)
    .map(|(id, kind)| (*id, kind))
}
