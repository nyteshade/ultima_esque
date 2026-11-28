//! A person's head: the skull and the face as one sculpted surface, the eyes in their
//! sockets, the ears, and hair that grows from a hairline.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, tilted_egg};
use super::hair::{HairStyle, hair};
use super::head_measure::HeadMeasure;
use super::head_shape::skull;
use super::parts::{BODY, skin};

/// The head alone, for a test to measure: the skull, the face, the eyes, the ears and the
/// hair, in the figure's own space.
#[must_use]
pub fn head_only(detail: &Detail, number: u64, woman: bool) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  add_head(&mut mesh, detail, number, woman);

  mesh
}

/// The head of the person whose number is `number`, with the hair in `style`, for a test
/// to measure each style.
#[must_use]
pub fn head_of_style(detail: &Detail, number: u64, woman: bool, style: HairStyle) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  add_head_of_style(&mut mesh, detail, number, woman, style);

  mesh
}

/// The skull and the face alone, without the ears or the hair, for a test to measure the
/// head's own width and depth.
#[must_use]
pub fn head_skull(detail: &Detail, number: u64, woman: bool) -> LifeMesh {
  let measure = HeadMeasure::of(number, woman);
  let [plain, lips, warm] = skull(&measure, detail);
  let mut mesh = LifeMesh::new();
  let skin_hung = Hung::on(BODY).dyed(Dye::Skin);

  mesh.add(&plain, &skin(), Shading::Round, skin_hung);
  mesh.add(&lips, &lips_paint(), Shading::Round, skin_hung);
  mesh.add(&warm, &warm_paint(), Shading::Round, skin_hung);

  mesh
}

/// The head of the person whose number is `number`, on the body: the skull, the face, the
/// eyes and the ears, and the hair of every style, each as its own piece, so that one
/// shared mesh serves every person and the renderer shows the style each one has.
pub(super) fn add_head(mesh: &mut LifeMesh, detail: &Detail, number: u64, woman: bool) {
  let measure = HeadMeasure::of(number, woman);
  let skin_hung = Hung::on(BODY).dyed(Dye::Skin);
  let round = Shading::Round;
  let [plain, lips, warm] = skull(&measure, detail);

  mesh.add(&plain, &skin(), round, skin_hung);
  mesh.add(&lips, &lips_paint(), round, skin_hung);
  mesh.add(&warm, &warm_paint(), round, skin_hung);

  // On the horizon a head is a few pixels: eyes and ears are far smaller than one, and the
  // stand-in has few triangles to spend.
  if detail.lod != Lod::Horizon {
    add_eyes(mesh, detail, &measure);
    add_ears(mesh, detail, &measure);
  }

  for style in HairStyle::ALL {
    mesh.add(
      &hair(&measure, style, detail),
      &dyed_hair(),
      round,
      Hung::on(BODY).dyed(Dye::Hair).of(style.piece()),
    );
  }
}

/// The head of the person whose number is `number`, with the hair in `style` alone, for a
/// test to measure each style.
pub(super) fn add_head_of_style(
  mesh: &mut LifeMesh,
  detail: &Detail,
  number: u64,
  woman: bool,
  style: HairStyle,
) {
  let measure = HeadMeasure::of(number, woman);
  let skin_hung = Hung::on(BODY).dyed(Dye::Skin);
  let round = Shading::Round;
  let [plain, lips, warm] = skull(&measure, detail);

  mesh.add(&plain, &skin(), round, skin_hung);
  mesh.add(&lips, &lips_paint(), round, skin_hung);
  mesh.add(&warm, &warm_paint(), round, skin_hung);

  if detail.lod != Lod::Horizon {
    add_eyes(mesh, detail, &measure);
    add_ears(mesh, detail, &measure);
  }
  mesh.add(
    &hair(&measure, style, detail),
    &dyed_hair(),
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(style.piece()),
  );
}

/// The lips, a little redder than the skin: the skin dye is multiplied by this.
fn lips_paint() -> Paint {
  Paint::linear(LIP_SHADE, Surface::Plain).shaded(SKIN_SHADE)
}

/// The cheeks and the tip of the nose, a touch warmer than the rest.
fn warm_paint() -> Paint {
  Paint::linear(WARM_SHADE, Surface::Plain).shaded(SKIN_SHADE)
}

/// How much darker skin is underneath than on top, as `parts::skin` has it.
const SKIN_SHADE: f64 = 0.18;

/// The lips' colour as a share of the skin's: redder, and a little darker.
const LIP_SHADE: [f64; 3] = [1.0, 0.62, 0.6];

/// The cheeks' and nose tip's colour as a share of the skin's: a touch warmer.
const WARM_SHADE: [f64; 3] = [1.04, 0.94, 0.9];

/// The near-white hair is painted, which the hair dye is multiplied by.
const HAIR_SHADE: [f64; 3] = [0.94, 0.94, 0.94];

/// Paint for hair, which takes its colour from the hair dye.
fn dyed_hair() -> Paint {
  Paint::linear(HAIR_SHADE, Surface::Cloth).shaded(0.3)
}

/// The white of an eye, as sRGB bytes: an off-white, a little warm.
const EYE_WHITE: [u8; 3] = [0xe8, 0xe2, 0xd8];

/// The pupil, as sRGB bytes: near black.
const PUPIL: [u8; 3] = [0x14, 0x12, 0x10];

/// How far forward of an eye's middle the iris sits, as a share of the eye's half depth.
const IRIS_FORWARD: f64 = 0.86;

/// The iris's radius, as a share of the eye's half width.
const IRIS_SHARE: f64 = 0.52;

/// The pupil's radius, as a share of the iris's.
const PUPIL_SHARE: f64 = 0.45;

/// How far an eye's middle is set back from the surface of the face, in metres: it sits
/// in its socket, with the lids over it.
const EYE_INSET: f64 = 0.004;

/// The eyes: a white ball in each socket, with an iris and a pupil on its front.
fn add_eyes(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  let round = Shading::Round;
  let half = Vec3::new(
    measure.eye_width / 2.0,
    measure.eye_width / 2.0 * EYE_ROUND,
    measure.eye_width / 2.0 * EYE_ROUND,
  );

  for side in [-1.0, 1.0] {
    let at = measure.eye_at(side) - Vec3::new(0.0, 0.0, EYE_INSET);

    mesh.add(
      &egg(detail, at, half, NEAR_CUTS - 1),
      &Paint::new(EYE_WHITE, Surface::Plain),
      round,
      Hung::on(BODY),
    );
    mesh.add(
      &egg(
        detail,
        at + Vec3::new(0.0, 0.0, half.z * IRIS_FORWARD),
        half * IRIS_SHARE,
        NEAR_CUTS - 2,
      ),
      &Paint::linear(IRIS_WHITE, Surface::Glass),
      round,
      Hung::on(BODY).dyed(Dye::Accent),
    );
    mesh.add(
      &egg(
        detail,
        at + Vec3::new(0.0, 0.0, half.z * IRIS_FORWARD + half.z * IRIS_SHARE * 0.6),
        half * IRIS_SHARE * PUPIL_SHARE,
        NEAR_CUTS - 2,
      ),
      &Paint::new(PUPIL, Surface::Plain),
      round,
      Hung::on(BODY),
    );
  }
}

/// How tall an eye is against its width: an eye is a little wider than it is tall.
const EYE_ROUND: f64 = 0.72;

/// The iris is painted white and takes the person's eye colour from the accent dye.
const IRIS_WHITE: [f64; 3] = [1.0, 1.0, 1.0];

/// The ears: a shell on each side, from the brow line down to the base of the nose.
fn add_ears(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  let half = Vec3::new(
    measure.half_width * EAR_THICKNESS,
    measure.ear_height / 2.0,
    measure.ear_height / 2.0 * EAR_DEPTH,
  );

  for side in [-1.0, 1.0] {
    mesh.add(
      &tilted_egg(
        detail,
        measure.ear_at(side),
        half,
        Vec3::Y,
        -EAR_BACK * side,
        NEAR_CUTS - 2,
      ),
      &skin(),
      Shading::Round,
      Hung::on(BODY).dyed(Dye::Skin),
    );
  }
}

/// How thick an ear is, as a share of the head's half width.
const EAR_THICKNESS: f64 = 0.16;

/// How deep an ear is front to back, as a share of its height.
const EAR_DEPTH: f64 = 0.62;

/// How far an ear is laid back, in radians.
const EAR_BACK: f64 = 0.22;
