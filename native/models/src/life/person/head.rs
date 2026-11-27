//! A person's head: skull, jaw and chin, the face's features, the ears and the hair.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::lathe;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::parts::{BODY, dyed_cloth, skin};
use crate::math::Frame;

/// Middle of the skull, in metres from the soles: the head of the browser's figure is a
/// ball of 0.125 m about 1.7 m up; this one is the same height, an egg longer than wide.
const SKULL_AT: Vec3 = Vec3::new(0.0, 1.715, -0.005);

/// Half the skull's width, height and depth, in metres: a head 17.6 cm wide, 22 cm from
/// crown to brow line and 20.6 cm from brow to back, as a grown head measures.
const SKULL: Vec3 = Vec3::new(0.088, 0.112, 0.103);

/// Middle and half-size of the jaw and cheeks, in metres: narrower than the skull and
/// forward of it, so the face tapers to the chin.
const JAW_AT: Vec3 = Vec3::new(0.0, 1.645, 0.03);
/// See [`JAW_AT`].
const JAW: Vec3 = Vec3::new(0.07, 0.065, 0.075);

/// Middle and half-size of the chin, in metres.
const CHIN_AT: Vec3 = Vec3::new(0.0, 1.607, 0.072);
/// See [`CHIN_AT`].
const CHIN: Vec3 = Vec3::new(0.032, 0.026, 0.03);

/// The bridge of the nose, and its tip, in metres; and how far the bridge leans out from
/// upright, in radians.
const NOSE_AT: Vec3 = Vec3::new(0.0, 1.69, 0.099);
/// See [`NOSE_AT`].
const NOSE: Vec3 = Vec3::new(0.011, 0.026, 0.015);
/// See [`NOSE_AT`].
const NOSE_LEAN: f64 = 0.35;
/// See [`NOSE_AT`].
const NOSE_TIP_AT: Vec3 = Vec3::new(0.0, 1.669, 0.11);
/// See [`NOSE_AT`].
const NOSE_TIP: Vec3 = Vec3::new(0.012, 0.011, 0.012);

/// How far each eye is from the middle of the face, its height and how far forward, in
/// metres: eyes an eye's width apart, half way down the head.
const EYE_AT: Vec3 = Vec3::new(0.033, 1.715, 0.087);
/// Half-size of the white of an eye, in metres.
const EYE: Vec3 = Vec3::new(0.0145, 0.0105, 0.009);
/// How far forward of the eye's middle the iris sits, and its half-size, in metres.
const IRIS_FORWARD: f64 = 0.0088;
/// See [`IRIS_FORWARD`].
const IRIS: Vec3 = Vec3::new(0.0072, 0.0072, 0.0025);
/// The white of the eye and the iris, as sRGB bytes: an off-white and a dark brown.
const EYE_WHITE: [u8; 3] = [0xe6, 0xe0, 0xd4];
/// See [`EYE_WHITE`].
const IRIS_BROWN: [u8; 3] = [0x3a, 0x2a, 0x1e];

/// Each brow: from its inner end to its outer, in metres, and its thickness as a radius.
const BROW_FROM: Vec3 = Vec3::new(0.013, 1.739, 0.095);
/// See [`BROW_FROM`].
const BROW_TO: Vec3 = Vec3::new(0.054, 1.734, 0.083);
/// See [`BROW_FROM`].
const BROW_RADIUS: f64 = 0.0055;

/// The lips: middle and half-size in metres, and their colour as a share of the skin's.
const LIPS_AT: Vec3 = Vec3::new(0.0, 1.643, 0.102);
/// See [`LIPS_AT`].
const LIPS: Vec3 = Vec3::new(0.022, 0.0065, 0.008);
/// See [`LIPS_AT`].
const LIP_SHADE: [f64; 3] = [0.78, 0.52, 0.5];

/// Each ear: its middle (to the figure's +x side), its half-size and how far it is laid
/// back, in metres and radians.
const EAR_AT: Vec3 = Vec3::new(0.088, 1.703, -0.008);
/// See [`EAR_AT`].
const EAR: Vec3 = Vec3::new(0.011, 0.029, 0.018);
/// See [`EAR_AT`].
const EAR_BACK: f64 = 0.2;

/// The hair: a shell over the skull, given as its outline from the crown down its inner
/// face to its rim, then back up its outer face (so its outside is on the right), in metres from the skull's
/// middle (radius, height). It is then tipped back so its rim runs from the brow to the
/// nape.
const HAIR_PROFILE: [(f64, f64); 10] = [
  (0.0, 0.114),
  (0.05, 0.106),
  (0.084, 0.074),
  (0.093, 0.03),
  (0.09, -0.012),
  (0.104, -0.012),
  (0.104, 0.03),
  (0.094, 0.078),
  (0.062, 0.112),
  (0.0, 0.124),
];
/// How far the hair is tipped back, in radians, and how much deeper than wide it is.
const HAIR_TIP: f64 = -0.68;
/// See [`HAIR_TIP`].
const HAIR_DEPTH: f64 = 1.18;
/// How many sides the hair's shell has up close.
const HAIR_SIDES: usize = 24;

/// Sides round a brow up close.
const BROW_SIDES: usize = 6;

/// The head, face and hair, on the body.
pub(super) fn add_head(mesh: &mut LifeMesh, detail: &Detail) {
  let skin_hung = Hung::on(BODY).dyed(Dye::Skin);
  let round = Shading::Round;

  mesh.add(
    &egg(detail, SKULL_AT, SKULL, NEAR_CUTS),
    &skin(),
    round,
    skin_hung,
  );
  mesh.add(
    &egg(detail, JAW_AT, JAW, NEAR_CUTS - 1),
    &skin(),
    round,
    skin_hung,
  );

  if detail.shows(CHIN.x) {
    mesh.add(
      &egg(detail, CHIN_AT, CHIN, NEAR_CUTS - 1),
      &skin(),
      round,
      skin_hung,
    );
  }

  if detail.shows(NOSE.x) {
    mesh.add(
      &tilted_egg(detail, NOSE_AT, NOSE, Vec3::X, NOSE_LEAN, NEAR_CUTS - 1),
      &skin(),
      round,
      skin_hung,
    );
    mesh.add(
      &egg(detail, NOSE_TIP_AT, NOSE_TIP, NEAR_CUTS - 1),
      &skin(),
      round,
      skin_hung,
    );
  }

  for side in [-1.0, 1.0] {
    let mirrored = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);

    if detail.shows(EYE.y * 2.0) {
      let eye_at = mirrored(EYE_AT);

      mesh.add(
        &egg(detail, eye_at, EYE, NEAR_CUTS - 1),
        &Paint::new(EYE_WHITE, Surface::Plain),
        round,
        Hung::on(BODY),
      );
      mesh.add(
        &egg(
          detail,
          eye_at + Vec3::new(0.0, 0.0, IRIS_FORWARD),
          IRIS,
          NEAR_CUTS - 2,
        ),
        &Paint::new(IRIS_BROWN, Surface::Glass),
        round,
        Hung::on(BODY),
      );
      mesh.add(
        &limb(
          detail,
          &[
            (mirrored(BROW_FROM), BROW_RADIUS),
            (mirrored(BROW_TO), BROW_RADIUS),
          ],
          BROW_SIDES,
        ),
        &dyed_cloth(),
        round,
        Hung::on(BODY).dyed(Dye::Hair),
      );
    }

    if detail.shows(EAR.x * 2.0) {
      mesh.add(
        &tilted_egg(
          detail,
          mirrored(EAR_AT),
          EAR,
          Vec3::Y,
          -EAR_BACK * side,
          NEAR_CUTS - 2,
        ),
        &skin(),
        round,
        skin_hung,
      );
    }
  }

  if detail.shows(LIPS.y * 2.0) {
    mesh.add(
      &egg(detail, LIPS_AT, LIPS, NEAR_CUTS - 2),
      &Paint::linear(LIP_SHADE, Surface::Plain),
      round,
      skin_hung,
    );
  }

  add_hair(mesh, detail);
}

/// The hair over the skull, in the hair's colour.
fn add_hair(mesh: &mut LifeMesh, detail: &Detail) {
  let shell = lathe(&HAIR_PROFILE, detail.sides(HAIR_SIDES)).placed(
    &Frame::IDENTITY
      .scaled(Vec3::new(1.0, 1.0, HAIR_DEPTH))
      .turned_about(Vec3::X, HAIR_TIP)
      .moved(SKULL_AT),
  );

  mesh.add(
    &shell,
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Hair).of(LifePiece::Always),
  );
}
