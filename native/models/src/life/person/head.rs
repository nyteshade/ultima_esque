//! A person's head: the skull and the face as one sculpted surface painted corner by
//! corner, the eyes in their sockets with the lids that open on them, the brows, the ears,
//! and hair that grows from a hairline.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::brow::brow;
use super::eye_shape::{eye_ball, eye_fit, eye_lids, eye_paints};
use super::face_paint::tint;
use super::hair::{HairStyle, hair};
use super::head_measure::HeadMeasure;
use super::head_shape::skull;
use super::parts::{BODY, skin};

/// The head alone, for a test to measure: the skull, the face, the eyes, the brows, the
/// ears and the hair, in the figure's own space.
#[must_use]
pub fn head_only(detail: &Detail, number: u64, woman: bool) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  add_head(
    &mut mesh,
    detail,
    number,
    woman,
    HairStyle::of(number, woman),
  );

  mesh
}

/// The head of the person whose number is `number`, with the hair in `style`, for a test
/// to measure each style.
#[must_use]
pub fn head_of_style(detail: &Detail, number: u64, woman: bool, style: HairStyle) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  add_head(&mut mesh, detail, number, woman, style);

  mesh
}

/// The skull and the face alone, without the ears, the eyes or the hair, for a test to
/// measure the head's own width, depth and squares of the grid.
#[must_use]
pub fn head_skull(detail: &Detail, number: u64, woman: bool) -> LifeMesh {
  let measure = HeadMeasure::of(number, woman);
  let mut mesh = LifeMesh::new();

  add_face(&mut mesh, detail, &measure);

  mesh
}

/// The face, painted corner by corner so that its marks blend and no seam shows.
fn add_face(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  let face = *measure;
  let shade = move |point: Vec3| tint(&face, point);

  mesh.add_tinted(
    &skull(measure, detail),
    &skin(),
    Shading::Faced,
    Hung::on(BODY).dyed(Dye::Skin),
    shade,
  );
}

/// The head of the person whose number is `number`, on the body: the face, the eyes with
/// their lids, the brows and the ears, and the hair in `style` alone. A person's model is
/// built once for each style, so each one carries only the hair it shows.
pub(super) fn add_head(
  mesh: &mut LifeMesh,
  detail: &Detail,
  number: u64,
  woman: bool,
  style: HairStyle,
) {
  let measure = HeadMeasure::of(number, woman);
  let round = Shading::Round;

  add_face(mesh, detail, &measure);

  // On the horizon a head is a few pixels: eyes, brows and ears are far smaller than one,
  // and the stand-in has few triangles to spend.
  if detail.lod != Lod::Horizon {
    add_eyes(mesh, detail, &measure);
    add_ears(mesh, detail, &measure);
  }

  // The brows and the lids are a few millimetres of the face: only the level seen up
  // close has the triangles to spend on them.
  if detail.is_near() {
    add_lids(mesh, detail, &measure);
    add_brows(mesh, detail, &measure, woman);
  }

  let (shaped, shade) = hair(&measure, style, detail);

  mesh.add_shaded(
    &shaped,
    &dyed_hair(),
    round,
    Hung::on(BODY).dyed(Dye::Hair).of(style.piece()),
    shade,
  );
}

/// The near-white hair is painted, which the hair dye is multiplied by.
const HAIR_SHADE: [f64; 3] = [0.94, 0.94, 0.94];

/// How much darker hair is underneath than on top, 0–1. Less than cloth's: hair is a
/// closed mass now, so its underside is hidden, and the little that faces down (the ends
/// of a curtain, the bottom of a plait) must not read as a black band. Warmed by the sun
/// at its crown, it thins to a shadow under the strands.
const HAIR_UNDER_SHADE: f64 = 0.12;

/// Paint for hair, which takes its colour from the hair dye.
fn dyed_hair() -> Paint {
  Paint::linear(HAIR_SHADE, Surface::Cloth).shaded(HAIR_UNDER_SHADE)
}

/// How much of the skin's colour the lash line keeps: the dark edge of the upper lid.
const LASH_TINT: f64 = 0.35;

/// How much of the skin's colour the crease above the upper lid keeps.
const CREASE_TINT: f64 = 0.85;

/// How much of the skin's colour the lash line under the lower lid keeps: fainter than
/// the upper's, which is the dark edge of the lashes.
const LOWER_LASH_TINT: f64 = 0.62;

/// Which side of the figure each of a pair is on, as [`super::parts::SIDES`] has it.
const SIDES: [f64; 2] = super::parts::SIDES;

/// The eyes: a white ball in each socket with an iris and a pupil on its front, the lids
/// making the opening over it, and the lash line along the upper lid's edge.
fn add_eyes(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  let round = Shading::Round;
  let [white, iris, pupil] = eye_paints();

  for side in SIDES {
    let [ball, iris_shape, pupil_shape] = eye_ball(detail, &eye_fit(measure, side));
    mesh.add(&ball, &white, round, Hung::on(BODY));
    mesh.add(&iris_shape, &iris, round, Hung::on(BODY).dyed(Dye::Eye));
    mesh.add(&pupil_shape, &pupil, round, Hung::on(BODY));
  }
}

/// The lids over each eye, with the lash line along the upper one.
fn add_lids(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  let round = Shading::Round;
  let lash = skin().toned(LASH_TINT);
  let skin_hung = Hung::on(BODY).dyed(Dye::Skin);

  for side in SIDES {
    let [lash_line, upper, crease, lower_lash, lower] =
      eye_lids(detail, measure, &eye_fit(measure, side));

    mesh.add(&lash_line, &lash, round, skin_hung);
    mesh.add(&upper, &skin(), round, skin_hung);
    mesh.add(&crease, &skin().toned(CREASE_TINT), round, skin_hung);
    mesh.add(
      &lower_lash,
      &skin().toned(LOWER_LASH_TINT),
      round,
      skin_hung,
    );
    mesh.add(&lower, &skin(), round, skin_hung);
  }
}

/// The brows: a mass of hair on the brow ridge above each eye, which a hat or a hood
/// leaves showing.
fn add_brows(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure, woman: bool) {
  for side in SIDES {
    mesh.add(
      &brow(detail, measure, side, woman),
      &dyed_hair(),
      Shading::Soft,
      Hung::on(BODY).dyed(Dye::Hair),
    );
  }
}

/// The ears: a shell on each side, from the brow line down to the base of the nose.
fn add_ears(mesh: &mut LifeMesh, detail: &Detail, measure: &HeadMeasure) {
  use super::super::sculpt::{NEAR_CUTS, tilted_egg};

  let half = Vec3::new(
    measure.half_width * EAR_THICKNESS,
    measure.ear_height / 2.0,
    measure.ear_height / 2.0 * EAR_DEPTH,
  );

  for side in SIDES {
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
