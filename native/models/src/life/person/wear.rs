//! What a person may wear over the tunic and hose, each a piece some have and others
//! not: a gown's skirt, a cloak, a hood, a straw hat, a cap, an apron, long hair, a
//! beard and a helm.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::{NEAR_CUTS, egg, limb, slab, turned};
use super::parts::{BODY, CLOAK, dyed_cloth, iron};

/// A gown's skirt from the waist to the ankle, flaring: (radius, height). The browser's
/// skirt is a cone 0.62 m long about 0.62 m up; this one falls to 10 cm off the ground.
const SKIRT: [(f64, f64); 5] = [
  (0.32, 0.1),
  (0.325, 0.16),
  (0.27, 0.55),
  (0.215, 0.9),
  (0.176, 1.06),
];

/// How the skirt is stretched across and front to back.
const SKIRT_STRETCH: Vec3 = Vec3::new(1.06, 1.0, 0.9);

/// The cloak as it hangs from its bone: width at the shoulders and at the hem, length
/// and thickness, in metres. The browser's is a board 0.46 by 0.85; this one falls from
/// the shoulders to below the knee and wraps forward round the sides.
const CLOAK_TOP_WIDTH: f64 = 0.44;
/// See [`CLOAK_TOP_WIDTH`].
const CLOAK_HEM_WIDTH: f64 = 0.62;
/// See [`CLOAK_TOP_WIDTH`].
const CLOAK_LENGTH: f64 = 0.94;
/// See [`CLOAK_TOP_WIDTH`].
const CLOAK_THICKNESS: f64 = 0.02;
/// How far forward a cloak's edges wrap for each square metre of their distance from
/// its middle: 0.28 m out, an edge comes 9 cm forward.
const CLOAK_WRAP: f64 = 1.15;
/// Where the cloak's middle hangs: the browser's `0, 1.08, -0.15`, a little further back
/// so it clears the shoulder blades.
const CLOAK_AT: Vec3 = Vec3::new(0.0, 1.08, -0.165);
/// Squares the cloak is cut into across and down up close, so it can wrap and flare.
const CLOAK_CUTS: (usize, usize) = (10, 12);

/// The collar the cloak is fastened by, round the neck: radius and height of its band.
const COLLAR: [(f64, f64); 3] = [(0.12, 1.5), (0.105, 1.545), (0.075, 1.565)];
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
const HOOD_CAPE: [(f64, f64); 3] = [(0.27, 1.4), (0.2, 1.52), (0.08, 1.62)];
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

/// Long hair: the fuller back of the head and the plait that hangs from it.
const HAIR_BACK_AT: Vec3 = Vec3::new(0.0, 1.665, -0.058);
/// See [`HAIR_BACK_AT`].
const HAIR_BACK: Vec3 = Vec3::new(0.088, 0.098, 0.07);
/// See [`HAIR_BACK_AT`].
const PLAIT: [(Vec3, f64); 4] = [
  (Vec3::new(0.0, 1.66, -0.11), 0.034),
  (Vec3::new(0.0, 1.52, -0.135), 0.03),
  (Vec3::new(0.0, 1.36, -0.14), 0.02),
  (Vec3::new(0.0, 1.31, -0.138), 0.0),
];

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

/// Sides round a plait up close.
const PLAIT_SIDES: usize = 10;

/// The skirt, cloak, hood, hats, apron, hair and helm, each as its own piece.
pub(super) fn add_wear(mesh: &mut LifeMesh, detail: &Detail) {
  let round = Shading::Round;
  let cloth = dyed_cloth();

  mesh.add(
    &turned(detail, &SKIRT, WORN_SIDES, SKIRT_STRETCH, Vec3::ZERO),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Tunic).of(LifePiece::Skirt),
  );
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
    &egg(detail, HAIR_BACK_AT, HAIR_BACK, NEAR_CUTS - 1),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::LongHair),
  );
  mesh.add(
    &limb(detail, &PLAIT, PLAIT_SIDES),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::LongHair),
  );
  mesh.add(
    &egg(detail, BEARD_AT, BEARD, NEAR_CUTS - 1),
    &cloth,
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::Beard),
  );

  if detail.shows(MOUSTACHE[1].1) {
    mesh.add(
      &limb(detail, &MOUSTACHE, PLAIT_SIDES),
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
  mesh.add(
    &egg(detail, NASAL_AT, NASAL, NEAR_CUTS - 2),
    &iron(),
    Shading::Soft,
    Hung::on(BODY).of(LifePiece::Helm),
  );
}

/// The cloak on its own bone, wrapping forward at its edges and flaring to its hem, with
/// its collar on the body.
fn add_cloak(mesh: &mut LifeMesh, detail: &Detail) {
  let (across, down) = CLOAK_CUTS;
  let panel = slab(
    1.0,
    CLOAK_LENGTH,
    CLOAK_THICKNESS,
    detail.bands(across),
    detail.bands(down),
  )
  .bent(|at| {
    // 0 at the hem, 1 at the shoulders.
    let up = at.y / CLOAK_LENGTH + 0.5;
    let x = at.x * (CLOAK_HEM_WIDTH + (CLOAK_TOP_WIDTH - CLOAK_HEM_WIDTH) * up);

    Vec3::new(x, at.y, at.z + CLOAK_WRAP * x * x) + CLOAK_AT
  });

  mesh.add(
    &panel,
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
