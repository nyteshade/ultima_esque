//! A four-footed animal's neck and head: the neck from the shoulders, the skull, cheeks
//! and muzzle, the nose, the eyes, the ears and a mule's mane, all on the neck's bone.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::bones::{NECK, neck_pivot};
use super::build::Build;
use super::coat::{DARK, coat, dark};
use super::horns::add_headgear;

/// The neck starts this far back and down inside the shoulders, as shares of its own
/// radius, so it grows out of the body without a seam.
const NECK_ROOT_BACK: f64 = 0.6;

/// The neck's radius where it meets the head, as a share of the head's half-width.
const THROAT: f64 = 1.1;

/// Along the head, as shares of its length from the poll: the middle of the skull, of
/// the cheeks, of the muzzle and of the nose; and the eyes.
const SKULL_ALONG: f64 = 0.28;
/// See [`SKULL_ALONG`].
const CHEEK_ALONG: f64 = 0.45;
/// See [`SKULL_ALONG`].
const MUZZLE_ALONG: f64 = 0.76;
/// See [`SKULL_ALONG`].
const NOSE_ALONG: f64 = 0.97;
/// See [`SKULL_ALONG`].
const EYE_ALONG: f64 = 0.33;

/// Eyes: how far out to the side and up from the head's middle line they are, as shares
/// of its half-width, and their radius as a share of the half-width.
const EYE_OUT: f64 = 0.9;
/// See [`EYE_OUT`].
const EYE_UP: f64 = 0.28;
/// See [`EYE_OUT`].
const EYE_SIZE: f64 = 0.16;

/// Ears: how far out and up from the poll they stand, as shares of the head's
/// half-width, and how far they lean out from upright, in radians. The browser grazer's
/// ears lean out 1.1 radians.
const EAR_OUT: f64 = 0.75;
/// See [`EAR_OUT`].
const EAR_UP: f64 = 0.55;
/// See [`EAR_OUT`].
const EAR_LEAN: f64 = 1.1;

/// A mane along the top of the neck: its radius, as a share of the neck's.
const MANE: f64 = 0.22;

/// A sheep's woolly poll: half-size as shares of the head's half-width.
const WOOL_CAP: Vec3 = Vec3::new(1.05, 0.8, 1.2);

/// Sides round the neck up close.
const NECK_SIDES: usize = 20;

/// The neck and everything on the head.
pub(super) fn add_head(mesh: &mut LifeMesh, detail: &Detail, build: &Build) {
  let pivot = neck_pivot(build);
  let rise = Vec3::new(0.0, build.neck_rise.sin(), build.neck_rise.cos());
  let poll = pivot + rise * build.neck_length;
  let root = pivot - rise * (build.neck_radius * NECK_ROOT_BACK);
  let middle = pivot.lerp(poll, 0.5) - Vec3::new(0.0, build.neck_dip, 0.0);
  let neck_hung = Hung::on(NECK).dyed(Dye::Skin);

  mesh.add(
    &limb(
      detail,
      &[
        (root, build.neck_radius),
        (
          middle,
          (build.neck_radius + build.head_radius * THROAT) / 2.0,
        ),
        (poll, build.head_radius * THROAT),
      ],
      NECK_SIDES,
    ),
    &coat(),
    Shading::Round,
    neck_hung,
  );

  if build.mane {
    let up = Vec3::new(0.0, build.neck_radius * 0.85, 0.0);

    mesh.add(
      &limb(
        detail,
        &[
          (pivot + up, build.neck_radius * MANE),
          (poll + up * 0.6, build.neck_radius * MANE),
        ],
        NECK_SIDES / 2,
      ),
      &coat(),
      Shading::Round,
      Hung::on(NECK).dyed(Dye::Hair),
    );
  }

  // The head points forward and down by its droop: `along` runs from the poll to the
  // nose, `under` toward the jaw.
  let along = Vec3::new(0.0, -build.head_droop.sin(), build.head_droop.cos());
  let under = Vec3::new(0.0, -build.head_droop.cos(), -build.head_droop.sin());
  let at = |share: f64| poll + along * (build.head_length * share);
  let length = build.head_length;
  let radius = build.head_radius;
  let face = if build.fleece { dark() } else { coat() };
  let face_hung = if build.fleece {
    Hung::on(NECK)
  } else {
    neck_hung
  };

  mesh.add(
    &tilted_egg(
      detail,
      at(SKULL_ALONG),
      Vec3::new(radius, radius * 1.05, length * 0.34),
      Vec3::X,
      build.head_droop,
      NEAR_CUTS,
    ),
    &face,
    Shading::Round,
    face_hung,
  );
  mesh.add(
    &tilted_egg(
      detail,
      at(CHEEK_ALONG) + under * (radius * 0.4),
      Vec3::new(radius * 0.85, radius * 0.7, length * 0.3),
      Vec3::X,
      build.head_droop,
      NEAR_CUTS - 1,
    ),
    &face,
    Shading::Round,
    face_hung,
  );
  mesh.add(
    &tilted_egg(
      detail,
      at(MUZZLE_ALONG),
      Vec3::new(
        build.muzzle_radius,
        build.muzzle_radius * 1.05,
        length * 0.27,
      ),
      Vec3::X,
      build.head_droop,
      NEAR_CUTS - 1,
    ),
    &face,
    Shading::Round,
    face_hung,
  );

  if detail.shows(build.muzzle_radius) {
    mesh.add(
      &tilted_egg(
        detail,
        at(NOSE_ALONG),
        Vec3::new(
          build.muzzle_radius * 0.85,
          build.muzzle_radius * 0.7,
          length * 0.06,
        ),
        Vec3::X,
        build.head_droop,
        NEAR_CUTS - 2,
      ),
      &dark(),
      Shading::Round,
      Hung::on(NECK),
    );
  }

  if build.fleece {
    mesh.add(
      &egg(
        detail,
        poll + under * (-radius * 0.2),
        WOOL_CAP * radius,
        NEAR_CUTS - 1,
      ),
      &coat(),
      Shading::Round,
      neck_hung,
    );
  }

  for side in [-1.0, 1.0] {
    let eye =
      at(EYE_ALONG) + Vec3::new(side * radius * EYE_OUT, 0.0, 0.0) + under * (-radius * EYE_UP);

    if detail.shows(radius * EYE_SIZE * 2.0) {
      mesh.add(
        &egg(
          detail,
          eye,
          Vec3::new(1.0, 1.0, 1.0) * (radius * EYE_SIZE),
          NEAR_CUTS - 2,
        ),
        &Paint::new(DARK, Surface::Glass),
        Shading::Round,
        Hung::on(NECK),
      );
    }

    let (ear_length, ear_width) = build.ear;
    let ear = poll
      + Vec3::new(side * radius * EAR_OUT, 0.0, 0.0)
      + under * (-radius * EAR_UP - ear_length * 0.4);

    mesh.add(
      &tilted_egg(
        detail,
        ear,
        Vec3::new(ear_width * 0.45, ear_length * 0.5, ear_width),
        Vec3::Z,
        -side * EAR_LEAN,
        NEAR_CUTS - 2,
      ),
      &coat(),
      Shading::Round,
      neck_hung,
    );
  }

  add_headgear(mesh, detail, build, poll, under);
}
