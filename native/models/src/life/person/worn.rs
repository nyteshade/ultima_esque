//! What a person wears on the head and over the shoulders: a hood, a straw hat, a cap, an
//! apron, a beard and a helm. The skirt and the cloak, which hang from the body and fall in
//! folds, are in `wear.rs`.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::{NEAR_CUTS, egg, limb, slab, turned};
use super::parts::{BODY, dyed_cloth, iron};

/// The hood: a shell over the head and its short cape over the shoulders.
const HOOD: [(f64, f64); 10] = [
  (0.0, 0.126),
  (0.06, 0.118),
  (0.1, 0.086),
  (0.114, 0.03),
  (0.112, -0.05),
  (0.128, -0.05),
  (0.13, 0.03),
  (0.116, 0.092),
  (0.07, 0.132),
  (0.0, 0.142),
];
/// Where the hood's middle is, how far it is tipped back and how much deeper than wide.
const HOOD_AT: Vec3 = Vec3::new(0.0, 1.705, -0.018);
/// See [`HOOD_AT`].
const HOOD_TIP: f64 = -0.9;
/// See [`HOOD_AT`].
const HOOD_DEPTH: f64 = 1.12;
/// The hood's cape over the shoulders: (radius, height).
const HOOD_CAPE: [(f64, f64); 3] = [(0.27, 1.40), (0.20, 1.52), (0.08, 1.62)];
/// See [`HOOD_CAPE`].
const HOOD_CAPE_STRETCH: Vec3 = Vec3::new(1.12, 1.0, 0.86);

/// A straw hat's brim and crown: (radius, height), the brim a lens that droops at its
/// edge by [`BRIM_DROOP`] metres.
const BRIM: [(f64, f64); 6] = [
  (0.0, 1.786),
  (0.14, 1.786),
  (0.282, 1.78),
  (0.28, 1.792),
  (0.14, 1.8),
  (0.0, 1.8),
];
/// See [`BRIM`].
const BRIM_DROOP: f64 = 0.035;
/// How far the brim reaches from the hat's middle, in metres: its widest in [`BRIM`].
const BRIM_REACH: f64 = 0.282;
/// See [`BRIM`].
const CROWN: [(f64, f64); 4] = [(0.118, 1.786), (0.113, 1.86), (0.09, 1.892), (0.0, 1.9)];
/// Straw, as sRGB bytes. Same value as `straw` in character.js.
const STRAW: [u8; 3] = [0xcd, 0xb4, 0x5e];

/// A close cap: (radius, height), sitting a little back on the head.
const CAP: [(f64, f64); 5] = [
  (0.112, 1.77),
  (0.114, 1.8),
  (0.1, 1.842),
  (0.06, 1.862),
  (0.0, 1.867),
];
/// See [`CAP`].
const CAP_AT: Vec3 = Vec3::new(0.0, 0.0, -0.01);

/// An apron: width, length and thickness, where its top hangs, how far forward its hem
/// hangs of its top, and how far it curves back round the body. It is tied snug at the
/// belt over the tunic, hangs close before the thighs and just clear of the knees, and
/// wraps round them at its sides: hung 4 cm off the belly and falling 6 cm forward, it
/// stood out like a board.
const APRON: (f64, f64, f64) = (0.34, 0.5, 0.012);
/// See [`APRON`].
const APRON_TOP: Vec3 = Vec3::new(0.0, 1.04, 0.14);
/// See [`APRON`].
const APRON_FALL: f64 = 0.015;
/// See [`APRON`].
const APRON_CURVE: f64 = 2.4;
/// The soft folds an apron falls in from the belt, where it is gathered: how far apart
/// they are across it, in metres, and how deep they are at the belt and at the hem.
const APRON_FOLD_EVERY: f64 = 0.085;
/// See [`APRON_FOLD_EVERY`].
const APRON_FOLD_DEPTH: (f64, f64) = (0.003, 0.010);
/// Bands across the apron, enough for four to each fold.
const APRON_BANDS_ACROSS: usize = 16;

/// A beard over the jaw and the moustache above the lips.
const BEARD_AT: Vec3 = Vec3::new(0.0, 1.622, 0.068);
/// See [`BEARD_AT`].
const BEARD: Vec3 = Vec3::new(0.07, 0.052, 0.05);
/// See [`BEARD_AT`].
const MOUSTACHE: [(Vec3, f64); 3] = [
  (Vec3::new(-0.03, 1.648, 0.098), 0.007),
  (Vec3::new(0.0, 1.656, 0.108), 0.009),
  (Vec3::new(0.03, 1.648, 0.098), 0.007),
];

/// An iron helm: (radius, height), with the band of its rim.
const HELM: [(f64, f64); 6] = [
  (0.121, 1.722),
  (0.124, 1.745),
  (0.122, 1.79),
  (0.106, 1.845),
  (0.06, 1.876),
  (0.0, 1.884),
];
/// The bar down a helm's front over the nose: middle and half-size.
const NASAL_AT: Vec3 = Vec3::new(0.0, 1.725, 0.118);
/// See [`NASAL_AT`].
const NASAL: Vec3 = Vec3::new(0.008, 0.035, 0.007);

/// Sides round anything turned that is worn, up close.
const WORN_SIDES: usize = 28;

/// Sides round a moustache up close.
const MOUSTACHE_SIDES: usize = 10;

/// The hood, hats, apron, beard and helm, each as its own piece.
pub(super) fn add_worn(mesh: &mut LifeMesh, detail: &Detail) {
  let round = Shading::Round;
  let cloth = dyed_cloth();

  mesh.add(
    &crate::shape::lathe(&HOOD, detail.sides(WORN_SIDES)).placed(
      &crate::math::Frame::IDENTITY
        .scaled(Vec3::new(1.0, 1.0, HOOD_DEPTH))
        .turned_about(Vec3::X, HOOD_TIP)
        .moved(HOOD_AT),
    ),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Hood),
  );
  mesh.add(
    &turned(
      detail,
      &HOOD_CAPE,
      WORN_SIDES,
      HOOD_CAPE_STRETCH,
      Vec3::ZERO,
    ),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Hood),
  );

  let straw = Paint::new(STRAW, Surface::Thatch).shaded(0.2);
  let brim = turned(
    detail,
    &BRIM,
    WORN_SIDES,
    Vec3::new(1.0, 1.0, 1.0),
    Vec3::ZERO,
  )
  .bent(|at| {
    let out = at.x.hypot(at.z) / BRIM_REACH;

    Vec3::new(at.x, at.y - BRIM_DROOP * out * out, at.z)
  });

  mesh.add(&brim, &straw, round, Hung::on(BODY).of(LifePiece::StrawHat));
  mesh.add(
    &turned(
      detail,
      &CROWN,
      WORN_SIDES,
      Vec3::new(1.0, 1.0, 1.0),
      Vec3::ZERO,
    ),
    &straw,
    round,
    Hung::on(BODY).of(LifePiece::StrawHat),
  );
  mesh.add(
    &turned(detail, &CAP, WORN_SIDES, Vec3::new(1.0, 1.0, 1.0), CAP_AT),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Cap),
  );
  add_apron(mesh, detail);

  mesh.add(
    &egg(detail, BEARD_AT, BEARD, NEAR_CUTS - 1),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::Beard),
  );

  if detail.shows(MOUSTACHE[1].1) {
    mesh.add(
      &limb(detail, &MOUSTACHE, MOUSTACHE_SIDES),
      &cloth,
      round,
      Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::Beard),
    );
  }

  mesh.add(
    &turned(
      detail,
      &HELM,
      WORN_SIDES,
      Vec3::new(1.0, 1.0, 1.06),
      Vec3::ZERO,
    ),
    &iron(),
    round,
    Hung::on(BODY).of(LifePiece::Helm),
  );
  if detail.shows(NASAL.y * 2.0) {
    mesh.add(
      &egg(detail, NASAL_AT, NASAL, NEAR_CUTS - 2),
      &iron(),
      Shading::Soft,
      Hung::on(BODY).of(LifePiece::Helm),
    );
  }
}

/// An apron hung from the belt, curving back round the body.
fn add_apron(mesh: &mut LifeMesh, detail: &Detail) {
  let (width, length, thickness) = APRON;
  let panel = slab(
    width,
    length,
    thickness,
    detail.bands(APRON_BANDS_ACROSS),
    detail.bands(6),
  )
  .bent(|at| {
    // 0 at the top, 1 at the hem.
    let down = 0.5 - at.y / length;
    let fold_depth = APRON_FOLD_DEPTH.0 + (APRON_FOLD_DEPTH.1 - APRON_FOLD_DEPTH.0) * down;
    let fold = fold_depth * (at.x * std::f64::consts::TAU / APRON_FOLD_EVERY).cos();

    Vec3::new(
      at.x,
      APRON_TOP.y - length * down,
      APRON_TOP.z + APRON_FALL * down - APRON_CURVE * at.x * at.x + fold + at.z,
    )
  });

  mesh.add(
    &panel,
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Accent).of(LifePiece::Apron),
  );
}
