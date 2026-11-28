//! What a person may wear over the tunic and hose, each a piece some have and others not: a
//! gown's skirt, a cloak, a hood, a straw hat, a cap, an apron, a beard and a helm. The hair
//! is not worn but grown: it is in `hair.rs`.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::{NEAR_CUTS, egg, limb, slab, turned};
use super::body::{hip_on, hip_share, trunk_at};
use super::loft::{folded_ring, loft, panel};
use super::parts::{BODY, CLOAK, dyed_cloth, iron};

/// Where the skirt's waist is, in metres above the soles.
const SKIRT_TOP: f64 = 1.06;

/// Where the skirt's hem is, in metres: 10 cm off the ground.
const SKIRT_HEM: f64 = 0.10;

/// How far the skirt stands off the body at the waist, in metres.
const SKIRT_TOP_OUT: f64 = 0.020;

/// How far it stands off at the hem, in metres: it falls away from the hips.
const SKIRT_HEM_OUT: f64 = 0.150;

/// How deep the skirt's folds are at the hem, in metres: 2 cm.
const SKIRT_FOLD: f64 = 0.020;

/// How many folds go round the skirt.
const SKIRT_FOLDS: usize = 11;

/// How far the hem waves up and down, in metres: the hem is not flat.
const HEM_WAVE: f64 = 0.030;

/// How many waves go round the hem.
const HEM_WAVES: usize = 7;

/// Sides round the skirt up close.
const SKIRT_SIDES: usize = 32;

/// The skirt's rings, in metres above the soles, from the hem up to the waist.
const SKIRT_RINGS: [f64; 8] = [0.10, 0.20, 0.32, 0.46, 0.62, 0.78, 0.92, 1.06];

/// The cloak: where its top is, in metres above the soles, and where its hem is.
const CLOAK_TOP: f64 = 1.50;
/// See [`CLOAK_TOP`].
const CLOAK_HEM: f64 = 0.42;

/// How far the cloak stands off the body at the shoulders, in metres.
const CLOAK_TOP_OUT: f64 = 0.045;

/// How far it stands off at the hem, in metres.
const CLOAK_HEM_OUT: f64 = 0.130;

/// How deep the cloak's folds are, in metres: 3 cm.
const CLOAK_FOLD: f64 = 0.030;

/// How many folds go round the cloak.
const CLOAK_FOLDS: usize = 9;

/// How far round the body the cloak wraps, in radians: from one shoulder round the back to
/// the other, a little past half a turn each way.
const CLOAK_WRAP: f64 = 2.35;

/// How thick the cloak's cloth is, in metres.
const CLOAK_THICKNESS: f64 = 0.012;

/// How many points across the cloak up close.
const CLOAK_ACROSS: usize = 26;

/// The cloak's rings, in metres above the soles, from the hem up to the shoulders.
const CLOAK_RINGS: [f64; 7] = [0.42, 0.58, 0.76, 0.96, 1.16, 1.34, 1.50];

/// The collar the cloak is fastened by, round the neck: radius and height of its band.
const COLLAR: [(f64, f64); 3] = [(0.115, 1.50), (0.100, 1.545), (0.072, 1.565)];
/// See [`COLLAR`].
const COLLAR_STRETCH: Vec3 = Vec3::new(1.1, 1.0, 0.85);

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

/// An apron: width, length and thickness, where its top hangs and how far it curves back
/// round the body.
const APRON: (f64, f64, f64) = (0.34, 0.5, 0.012);
/// See [`APRON`].
const APRON_TOP: Vec3 = Vec3::new(0.0, 1.04, 0.16);
/// See [`APRON`].
const APRON_FALL: f64 = 0.06;
/// See [`APRON`].
const APRON_CURVE: f64 = 1.4;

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

/// The skirt, cloak, hood, hats, apron, beard and helm, each as its own piece.
pub(super) fn add_wear(mesh: &mut LifeMesh, detail: &Detail) {
  let round = Shading::Round;
  let cloth = dyed_cloth();

  add_skirt(mesh, detail);
  add_cloak(mesh, detail);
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

/// A gown's skirt: from the waist, following the hips, then falling in vertical folds to a
/// wavy hem at the ankles.
fn add_skirt(mesh: &mut LifeMesh, detail: &Detail) {
  let sides = detail.sides(SKIRT_SIDES);
  let rings: Vec<Vec<Vec3>> = SKIRT_RINGS
    .iter()
    .map(|&y| {
      // 0 at the waist, 1 at the hem.
      let down = ((SKIRT_TOP - y) / (SKIRT_TOP - SKIRT_HEM)).clamp(0.0, 1.0);
      let (across, depth) = trunk_at(y.min(SKIRT_TOP));
      let out = SKIRT_TOP_OUT + (SKIRT_HEM_OUT - SKIRT_TOP_OUT) * down * down;
      let at = Vec3::new(0.0, y, 0.0);
      let mut ring = folded_ring(
        at,
        across + out,
        depth + out,
        sides,
        SKIRT_FOLDS,
        SKIRT_FOLD * down,
      );

      // The hem waves up and down, so it is not a flat circle.
      if y <= SKIRT_HEM {
        for (step, point) in ring.iter_mut().enumerate() {
          let angle = std::f64::consts::TAU * real(step) / real(sides);

          point.y += HEM_WAVE * (real(HEM_WAVES) * angle).sin();
        }
      }

      ring
    })
    .collect();

  // The gown follows the hips by the same rule the body's own skin does, so that a sitter's
  // gown goes with the thighs instead of standing off them.
  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    Hung::on(BODY)
      .with_blend(hip_on(at.x), hip_share(at.y))
      .dyed(Dye::Tunic)
      .of(LifePiece::Skirt)
  });
}

/// The cloak: hung from both shoulders, wrapping round them and clasped at the throat, and
/// falling in deep vertical folds to a curved hem at the calf.
fn add_cloak(mesh: &mut LifeMesh, detail: &Detail) {
  let across = detail.bands(CLOAK_ACROSS);
  let rows: Vec<Vec<Vec3>> = CLOAK_RINGS
    .iter()
    .map(|&y| {
      // 0 at the hem, 1 at the shoulders.
      let up = ((y - CLOAK_HEM) / (CLOAK_TOP - CLOAK_HEM)).clamp(0.0, 1.0);
      let (body_across, body_depth) = trunk_at(y.min(1.46));
      let out = CLOAK_TOP_OUT + (CLOAK_HEM_OUT - CLOAK_TOP_OUT) * (1.0 - up) * (1.0 - up);
      let half_across = body_across + out;
      let half_depth = body_depth + out;

      (0..=across)
        .map(|step| {
          let share = real(step) / real(across);
          // From one shoulder, round the back, to the other: the back is the -z side.
          let angle = -std::f64::consts::FRAC_PI_2 + CLOAK_WRAP * (share - 0.5) * 2.0;
          let fold = CLOAK_FOLD * (1.0 - up) * (real(CLOAK_FOLDS) * angle).sin();
          let mut point = Vec3::new(
            (half_across + fold) * angle.cos(),
            y,
            (half_depth + fold) * angle.sin(),
          );

          // The hem curves: it is lowest at the back and lifts toward the shoulders.
          if y <= CLOAK_HEM {
            point.y += 0.05 * (1.0 - (share - 0.5).abs() * 2.0);
          }

          point
        })
        .collect()
    })
    .collect();

  mesh.add(
    &panel(&rows, CLOAK_THICKNESS),
    &dyed_cloth(),
    Shading::Round,
    Hung::on(CLOAK).dyed(Dye::Cloak).of(LifePiece::Cloak),
  );
  mesh.add(
    &turned(detail, &COLLAR, WORN_SIDES, COLLAR_STRETCH, Vec3::ZERO),
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Cloak),
  );
}

/// An apron hung from the belt, curving back round the body.
fn add_apron(mesh: &mut LifeMesh, detail: &Detail) {
  let (width, length, thickness) = APRON;
  let panel = slab(width, length, thickness, detail.bands(8), detail.bands(6)).bent(|at| {
    // 0 at the top, 1 at the hem.
    let down = 0.5 - at.y / length;

    Vec3::new(
      at.x,
      APRON_TOP.y - length * down,
      APRON_TOP.z + APRON_FALL * down - APRON_CURVE * at.x * at.x + at.z,
    )
  });

  mesh.add(
    &panel,
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Accent).of(LifePiece::Apron),
  );
}
