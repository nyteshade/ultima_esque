//! A place setting: a plate with a loaf, a mug and a knife.

use std::f64::consts::PI;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::{lump, tube};

use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::{iron, plain, wood_of};
use super::super::piece::Piece;

/// Colour of a turned wooden plate. Same value as the plate in
/// `renderer/interiors/furniture/tableware.js`.
const PLATE: [u8; 3] = [0x8a, 0x6a, 0x42];

/// Colour of a loaf's crust. Same value as the loaf in tableware.js.
const CRUST: [u8; 3] = [0xc9, 0xa5, 0x6a];

/// Colour of a tankard. Same value as the tankard in tableware.js.
const TANKARD: [u8; 3] = [0x7a, 0x6a, 0x52];

/// Radius of the plate, in metres. Same value as in tableware.js, near enough: a
/// nine-inch trencher.
const PLATE_RADIUS: f64 = 0.11;

/// Height of the plate's rim, in metres.
const PLATE_RIM: f64 = 0.02;

/// Sides of the plate up close.
const PLATE_SIDES: usize = 16;

/// Where the plate stands, in metres east of the setting's middle.
const PLATE_X: f64 = -0.08;

/// The loaf's width, height and length, in metres: a small round loaf.
const LOAF: [f64; 3] = [0.1, 0.055, 0.13];

/// Radius of the mug, in metres. Same value as the tankard in tableware.js.
const MUG_RADIUS: f64 = 0.045;

/// Height of the mug, in metres. Same value as in tableware.js.
const MUG_HEIGHT: f64 = 0.13;

/// Thickness of the mug's wall, in metres.
const MUG_WALL: f64 = 0.007;

/// Sides of the mug up close.
const MUG_SIDES: usize = 12;

/// How far the handle stands out from the mug, in metres.
const HANDLE_REACH: f64 = 0.03;

/// Thickness of the handle, as a radius in metres.
const HANDLE_RADIUS: f64 = 0.006;

/// How many pieces the handle's curve is cut into up close.
const HANDLE_BANDS: usize = 6;

/// Where the mug stands, in metres east of the setting's middle.
const MUG_X: f64 = 0.12;

/// The knife's blade: width, thickness and length, in metres.
const BLADE: [f64; 3] = [0.018, 0.003, 0.11];

/// The knife's handle: width, thickness and length, in metres.
const HAFT: [f64; 3] = [0.016, 0.012, 0.08];

/// Adds a mug with a handle, standing on the origin of the placement in force.
pub(in crate::furniture) fn mug(kit: &mut Kit, paint: &Paint) {
  let inside = MUG_RADIUS - MUG_WALL;
  let profile = [
    (MUG_RADIUS * MUG_FOOT, 0.0),
    (MUG_RADIUS, MUG_HEIGHT),
    (inside, MUG_HEIGHT),
    (inside, MUG_WALL * 2.0),
    (0.0, MUG_WALL * 2.0),
  ];

  kit.turned(paint, &profile, MUG_SIDES, Vec3::ZERO);

  if kit.shows(MUG_HEIGHT) {
    let bands = kit.detail.bands(HANDLE_BANDS).max(2);
    let path: Vec<(Vec3, f64)> = (0..=bands)
      .map(|at| {
        let angle = PI * crate::number::real(at) / crate::number::real(bands);
        let out = MUG_RADIUS * HANDLE_SUNK + HANDLE_REACH * angle.sin();

        (
          Vec3::new(
            out,
            MUG_HEIGHT
              * (HANDLE_SPAN.0 + (HANDLE_SPAN.1 - HANDLE_SPAN.0) * (1.0 - angle.cos()) / 2.0),
            0.0,
          ),
          HANDLE_RADIUS,
        )
      })
      .collect();

    kit.solid(tube(&path, HANDLE_SIDES), paint, Shading::Soft);
  }
}

/// Sides of the handle's cross-section.
const HANDLE_SIDES: usize = 5;

/// A place setting standing on y = 0: a wooden plate with a loaf on it, a mug and a
/// knife.
pub(in crate::furniture) fn tableware(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() || !kit.shows(MUG_HEIGHT) {
    // From far off a setting is a speck: one low block where the plate is.
    let extent = piece.extent();

    kit.block(
      &wood_of(PLATE),
      [extent.half_width, PLATE_RIM * 2.0, extent.half_depth],
      Vec3::new(PLATE_X, 0.0, 0.0),
    );

    return;
  }

  let well = PLATE_RIM * PLATE_OUTLINE[PLATE_WELL].1;

  kit.turned_to(
    &wood_of(PLATE),
    &PLATE_OUTLINE,
    (PLATE_RADIUS, PLATE_RIM),
    PLATE_SIDES,
    Vec3::new(PLATE_X, 0.0, 0.0),
  );

  let loaf = fitted(
    lump(1.0, kit.detail.cuts(LOAF_CUTS), LOAF_LUMPS, LOAF_SEED),
    Vec3::new(PLATE_X - LOAF[0] / 2.0, well, -LOAF[2] / 2.0),
    Vec3::new(PLATE_X + LOAF[0] / 2.0, well + LOAF[1], LOAF[2] / 2.0),
  );

  kit.solid(loaf, &plain(CRUST), Shading::Round);
  kit.within(
    &crate::math::Frame::at(Vec3::new(MUG_X, 0.0, MUG_Z)),
    |kit| mug(kit, &plain(TANKARD)),
  );

  // A knife is narrow, but a sixth of what the setting covers from above.
  if kit.shows(MUG_HEIGHT) {
    let z = PLATE_RADIUS + BLADE[0];

    kit.block(
      &iron(),
      [BLADE[2], BLADE[1], BLADE[0]],
      Vec3::new(PLATE_X - HAFT[2] / 2.0, 0.0, z),
    );
    kit.block(
      &wood_of(PLATE),
      [HAFT[2], HAFT[1], HAFT[0]],
      Vec3::new(PLATE_X + BLADE[2] / 2.0, 0.0, z),
    );
  }
}

/// How many times the loaf's ball is cut finer up close.
const LOAF_CUTS: u32 = 2;

/// How lumpy a loaf is, as a share of its radius.
const LOAF_LUMPS: f64 = 0.12;

/// The seed the loaf's lumps come from. Any fixed number serves.
const LOAF_SEED: u32 = 41;

/// How much wider the mug is at its foot than at its lip.
const MUG_FOOT: f64 = 1.08;

/// How far into the mug's wall the handle's ends are sunk, as a share of its radius.
const HANDLE_SUNK: f64 = 0.96;

/// Where the handle joins the mug, low and high, as shares of the mug's height.
const HANDLE_SPAN: (f64, f64) = (0.25, 0.75);

/// The plate's outline as (share of its radius, share of its rim's height): a foot, a
/// broad rim and a shallow well.
const PLATE_OUTLINE: [(f64, f64); 5] =
  [(0.6, 0.0), (1.0, 1.0), (0.92, 1.0), (0.6, 0.4), (0.0, 0.4)];

/// Which point of [`PLATE_OUTLINE`] is the floor of the plate's well.
const PLATE_WELL: usize = 3;

/// Where the mug stands, in metres south of the setting's middle.
const MUG_Z: f64 = 0.03;
