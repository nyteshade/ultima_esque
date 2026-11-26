//! A rock of volcanic country with a glowing core: `ember_rock_a`.

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::prop::{Prop, PropSize};
use crate::shape::lump;

use super::dice::Dice;
use super::parts::Parts;
use super::stone::{StoneLook, stone};
use super::stone_paint::{StoneTones, paint_stone};

/// The size of the ember rock. Volcanic bombs and blocks thrown from a vent are
/// 0.3–2 m; 0.9 m at the catalog's 0.7–1.6 gives 0.63–1.44 m. (The browser version's
/// was 1.8 m across.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.9,
  real_range: (0.3, 2.0),
  catalog_scale: (0.7, 1.6),
};

/// Radius of what the game's collision takes the rock for, in metres at scale 1. Same
/// value as `ember_rock` in `GIRTH` in `renderer/prop-colliders.js`.
const GIRTH: f64 = 0.6;

/// The shape of the crust: built just outside the collision's circle, deeply cracked.
const CRUST: StoneLook = StoneLook {
  half_width: 0.7,
  half_depth: 0.64,
  height: 0.9,
  lumpiness: 0.24,
  facets: 5,
  ledge: 0.0,
  cracks: 3,
};

/// Colour of the crust. Same value as `ember_rock_a` in
/// `renderer/models/props/index.js`: dark basalt with a rusty cast.
const BASALT: StoneTones = StoneTones {
  rock: [0x3a, 0x2c, 0x28],
  moss: None,
  lichen: None,
};

/// Colour of the glowing core. Same value as the `glow` of `ember_rock_a` in index.js.
const GLOW: [u8; 3] = [0xff, 0x8a, 0x2e];

/// Size of the core, as a share of the crust's. Same proportion as the 0.62 of
/// `renderer/models/props/rock.js`, a little larger so it reaches the floor of the
/// cracks, which go half of the way in.
const CORE_SHARE: f64 = 0.7;

/// How many times the crust's ball is cut up close: 3 gives 1,280 triangles.
const CUTS: u32 = 3;

/// How many times the core's ball is cut: 80 triangles, seen only through cracks.
const CORE_CUTS: u32 = 1;

/// How much one rock's size differs from another's, as a share either way.
const SIZE_SPREAD: f64 = 0.06;

/// Sets an ember rock's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 601;

/// An ember rock: a cracked dark crust with a core that glows through the cracks.
pub(super) fn ember_rock(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - SIZE_SPREAD, 1.0 + SIZE_SPREAD);
  let cuts = if detail.lod == Lod::Horizon {
    0
  } else {
    detail.cuts(CUTS)
  };
  let crust = stone(&StoneLook { height, ..CRUST }, cuts, &mut dice);

  paint_stone(&mut parts, &crust, &BASALT, &mut dice);

  if detail.lod != Lod::Horizon {
    // The crust's ball sits with its middle a little above the ground; so does the core.
    let middle = Vec3::new(0.0, height * CORE_LIFT, 0.0);
    let reach = Vec3::new(CRUST.half_width, height * CORE_RISE, CRUST.half_depth) * CORE_SHARE;
    let core =
      lump(1.0, CORE_CUTS, 0.0, prop.seed()).placed(&Frame::IDENTITY.scaled(reach).moved(middle));

    parts.solid(core, Paint::new(GLOW, Surface::Glow), Shading::Round, false);
  }

  let mut model = parts.built(height);

  model
    .colliders
    .push(Collider::round(0.0, 0.0, GIRTH, height));
  model
}

/// How high the middle of the crust's ball is, as a share of the rock's height: a stone
/// is fitted with 0.3 of its whole height below where it is cut off, which leaves its
/// middle at (1 / 0.7) / 2 - 0.3 / 0.7 = 0.29 of the height above the ground.
const CORE_LIFT: f64 = 0.29;

/// Half the crust's whole height, as a share of the rock's height above ground:
/// (1 / 0.7) / 2 = 0.71.
const CORE_RISE: f64 = 0.71;
