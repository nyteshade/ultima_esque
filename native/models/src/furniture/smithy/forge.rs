//! A smith's forge: a raised stone hearth under a hood.

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{lump, prism};

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{ember, soot, stone};
use super::super::piece::Piece;

/// Width of the forge, in metres: four and a half feet.
const WIDTH: f64 = 1.4;

/// Depth of the forge from the wall, in metres.
const DEPTH: f64 = 1.0;

/// Height of the hearth, in metres: 0.75, a little under the anvil's face, so iron is
/// drawn from the fire level with the hip.
const HEARTH: f64 = 0.75;

/// The stones the hearth is laid of: their length and their course height, in metres.
const STONE: (f64, f64) = (0.34, 0.19);

/// Height of the kerb round the fire bed, in metres.
const KERB: f64 = 0.09;

/// Width of the kerb, in metres.
const KERB_WIDTH: f64 = 0.16;

/// Height of the underside of the hood, in metres: 1.75, over the smith's bent head.
const HOOD_FOOT: f64 = 1.75;

/// How far the hood draws in on each side as it rises, as a share of its foot.
const HOOD_DRAW: f64 = 0.3;

/// Thickness of the wall behind the fire, in metres, that carries the hood.
const BACK: f64 = 0.2;

/// Width of each of the two piers that carry the hood's front corners, in metres.
const PIER: f64 = 0.14;

/// How many coals lie in the fire bed.
const COALS: usize = 22;

/// Radius of a coal, in metres: charcoal broken to the size of a walnut and larger.
const COAL: f64 = 0.045;

/// The share of the coals, at the heart of the fire, that glow.
const GLOWING: f64 = 0.45;

/// How many times a coal's lump is cut finer, up close.
const COAL_CUTS: u32 = 1;

/// The seed of the masonry and the coals. Any fixed number serves.
const SEED: u32 = 0x66_6f72;

/// Colour of the forge's light. Same value as the hearth's in
/// `renderer/interiors/furniture/hearth.js`.
const LIGHT: [u8; 3] = [0xff, 0x9a, 0x4a];

/// Strength of the forge's light: a blown charcoal fire, a little under a hearth's 13.
const LIGHT_POWER: f64 = 10.0;

/// The room a forge under a ceiling `height` metres up takes.
pub(in crate::furniture) fn forge_extent(height: f64) -> Extent {
  Extent::floor(WIDTH, DEPTH, height)
}

/// A forge against the wall to the north, its hood rising to `height` metres: a hearth
/// of coursed stone with a kerbed bed of charcoal glowing at its heart, a back wall
/// blackened with soot, two piers and a tapering hood.
pub(in crate::furniture) fn forge(kit: &mut Kit, piece: &Piece, height: f64) {
  // Low flames lick over the glowing heart of the heap, from its top.
  kit.light(
    LIGHT,
    LIGHT_POWER,
    [(WIDTH - KERB_WIDTH * 2.0) * GLOWING, FLAMES],
    Vec3::new(
      0.0,
      HEARTH + KERB / 2.0 + COAL * HEAP,
      (BACK - KERB_WIDTH) / 2.0,
    ),
  );

  if kit.is_stand_in() {
    kit.stand_in(piece, &stone());

    return;
  }

  let wall = -DEPTH / 2.0;
  let hood_foot = HOOD_FOOT.min(height - KERB);

  kit.coursed(&stone(), [WIDTH, HEARTH, DEPTH], Vec3::ZERO, STONE, SEED);

  // The kerb round the bed: front and two sides; the back wall closes the fourth.
  kit.worn(
    &stone(),
    [WIDTH, KERB, KERB_WIDTH],
    Vec3::new(0.0, HEARTH, (DEPTH - KERB_WIDTH) / 2.0),
  );

  for side in [-1.0, 1.0] {
    kit.worn(
      &stone(),
      [KERB_WIDTH, KERB, DEPTH - KERB_WIDTH - BACK],
      Vec3::new(
        side * (WIDTH - KERB_WIDTH) / 2.0,
        HEARTH,
        (BACK - KERB_WIDTH) / 2.0,
      ),
    );
    kit.worn(
      &stone(),
      [PIER, hood_foot - HEARTH - KERB, PIER],
      Vec3::new(
        side * (WIDTH - PIER) / 2.0,
        HEARTH + KERB,
        (DEPTH - PIER) / 2.0,
      ),
    );
  }

  kit.block(
    &stone().toned(SOOTED),
    [WIDTH, hood_foot - HEARTH, BACK],
    Vec3::new(0.0, HEARTH, wall + BACK / 2.0),
  );

  // The hood: a tapering box from its foot to the ceiling.
  let half = WIDTH / 2.0;
  let top = half * (1.0 - HOOD_DRAW);
  let rise = height - hood_foot;

  kit.solid(
    prism(
      &[(-half, 0.0), (half, 0.0), (top, rise), (-top, rise)],
      Vec3::new(0.0, hood_foot, wall),
      Vec3::new(0.0, hood_foot, -wall),
      Vec3::Y,
    ),
    &stone(),
    Shading::Flat,
  );

  // The bed of charcoal, and the coals heaped on it.
  let bed = [WIDTH - KERB_WIDTH * 2.0, DEPTH - KERB_WIDTH - BACK];
  let bed_z = (BACK - KERB_WIDTH) / 2.0;

  kit.block(
    &soot(),
    [bed[0], KERB / 2.0, bed[1]],
    Vec3::new(0.0, HEARTH, bed_z),
  );

  if !kit.shows(COAL) {
    kit.block(
      &ember(),
      [bed[0] * GLOWING, KERB * FAR_HEAP, bed[1] * GLOWING],
      Vec3::new(0.0, HEARTH + KERB / 2.0, bed_z),
    );

    return;
  }

  let mut rng = Mulberry32::new(SEED);

  for coal in 0..kit.detail.count(COALS).max(COALS / 2) {
    // Heaped toward the middle of the bed: the mean of two draws falls off outward.
    let spread = |rng: &mut Mulberry32| rng.next_f64() + rng.next_f64() - 1.0;
    let (x, z) = (spread(&mut rng), spread(&mut rng));
    let heart = 1.0 - x.abs().max(z.abs());
    let at = Vec3::new(
      x * (bed[0] / 2.0 - COAL),
      HEARTH + KERB / 2.0 + COAL * HEAP * heart,
      bed_z + z * (bed[1] / 2.0 - COAL),
    );
    let paint = if heart > 1.0 - GLOWING {
      ember()
    } else {
      soot()
    };
    let seed = SEED + u32::try_from(coal).unwrap_or(0);

    kit.solid(
      lump(COAL, kit.detail.cuts(COAL_CUTS), COAL_LUMPS, seed).moved(at),
      &paint,
      Shading::Flat,
    );
  }
}

/// Height of the flames over a charcoal fire, in metres: short, a hand or two, since
/// charcoal burns mostly as glowing coal.
const FLAMES: f64 = 0.2;

/// How much darker the wall behind the fire is than clean stone: years of soot.
const SOOTED: f64 = 0.35;

/// How high the coals are heaped at the heart of the fire, in coal radii.
const HEAP: f64 = 1.6;

/// How angular a coal is, as a share of its size.
const COAL_LUMPS: f64 = 0.3;

/// Height of the glowing heap seen from far off, in kerb heights.
const FAR_HEAP: f64 = 1.2;
