//! The kinds of ground cover: grass, wildflowers and crops. Mirrors `COVER_KINDS` and the
//! tables it names in `renderer/grass/grass-cover.js`.

/// How thickly grass grows on each terrain, 0–1. Terrains not listed grow none. Same
/// values as `GRASS_COVER` in grass-cover.js.
const GRASS_COVER: &[(&str, f64)] = &[
  ("grass", 1.0),
  ("scrub", 0.6),
  ("forest", 0.5),
  ("hills", 0.55),
  ("swamp", 0.65),
  ("savanna", 0.7),
  ("jungle", 0.7),
  ("taiga", 0.35),
  ("tundra", 0.3),
];

/// How thickly wildflowers grow on each terrain, 0–1. Same values as `FLOWER_COVER`.
const FLOWER_COVER: &[(&str, f64)] = &[
  ("grass", 1.0),
  ("scrub", 0.5),
  ("hills", 0.4),
  ("forest", 0.25),
  ("savanna", 0.2),
  ("tundra", 0.25),
  ("taiga", 0.15),
];

/// Where crops stand: on farmland and nowhere else. Same value as `CROP_COVER`.
const CROP_COVER: &[(&str, f64)] = &[("farmland", 1.0)];

/// One kind of ground cover: an entry of `COVER_KINDS` in grass-cover.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverKind {
  /// What it is called.
  pub name: &'static str,
  /// How many are tried for each square meter of ground.
  pub density: f64,
  /// How thickly it grows on each terrain, 0–1, by the terrain's ID. Terrains not listed
  /// grow none.
  pub cover: &'static [(&'static str, f64)],
  /// What sets its scatter apart from the other kinds'.
  pub salt: i32,
  /// How large one is drawn, 1 for the clump's own size: from the first number, by up to
  /// the second.
  pub scale: [f64; 2],
  /// Whether it comes in drifts of one colour.
  pub flowers: bool,
  /// Whether it is sown in plots.
  pub crop: bool,
}

impl CoverKind {
  /// How thickly this kind grows on the terrain of this ID, 0–1: 0 for one the table does
  /// not list. Mirrors `own(kind.cover, id) ?? 0`.
  #[must_use]
  pub fn cover_on(&self, terrain_id: &str) -> f64 {
    self
      .cover
      .iter()
      .find(|(id, _)| *id == terrain_id)
      .map_or(0.0, |&(_, share)| share)
  }
}

/// The kinds of ground cover, in the order they are scattered: grass, wildflowers, and the
/// crop that stands on farmland. Same values as `COVER_KINDS`.
pub const COVER_KINDS: [CoverKind; 3] = [
  CoverKind {
    name: "grass",
    density: 4.5,
    cover: GRASS_COVER,
    salt: 5150,
    scale: [0.7, 0.75],
    flowers: false,
    crop: false,
  },
  CoverKind {
    name: "flowers",
    density: 0.3,
    cover: FLOWER_COVER,
    salt: 6260,
    scale: [0.55, 0.4],
    flowers: true,
    crop: false,
  },
  CoverKind {
    name: "crop",
    density: 7.0,
    cover: CROP_COVER,
    salt: 7370,
    scale: [1.7, 0.35],
    flowers: false,
    crop: true,
  },
];
