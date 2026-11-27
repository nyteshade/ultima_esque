//! A rabbit, sitting.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};

use super::super::bone::Bone;
use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, tilted_egg};
use super::paints::{EYE_DARK, dyed_fur};

/// The bones of a rabbit: its body, and its ears, which the warren rule lays back as it
/// runs (`Rabbit::ears`), hinged where they leave the head.
#[must_use]
pub(crate) fn rabbit_bones() -> Vec<Bone> {
  vec![Bone::BODY, Bone::from(0, EARS_ROOT)]
}

/// Where the ears leave the head, in metres from the rabbit's own origin on the ground.
const EARS_ROOT: Vec3 = Vec3::new(0.0, 0.285, 0.12);

/// The haunches, the chest, the head and the muzzle: (middle, half-size). The browser's
/// rabbit is a ball of 0.13 m stretched to 0.34 m long; this one is the same size, its
/// weight in its haunches as a sitting rabbit's is.
const HAUNCH: (Vec3, Vec3) = (Vec3::new(0.0, 0.115, -0.045), Vec3::new(0.1, 0.112, 0.13));
/// See [`HAUNCH`].
const CHEST: (Vec3, Vec3) = (Vec3::new(0.0, 0.135, 0.055), Vec3::new(0.075, 0.09, 0.1));
/// See [`HAUNCH`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.235, 0.15), Vec3::new(0.052, 0.058, 0.07));
/// See [`HAUNCH`].
const MUZZLE: (Vec3, Vec3) = (Vec3::new(0.0, 0.22, 0.2), Vec3::new(0.034, 0.032, 0.035));
/// The pink of the nose and the inside of the ears.
const PINK: [u8; 3] = [0xc8, 0x8a, 0x84];
/// Where the nose and each eye are, and their sizes.
const NOSE: (Vec3, f64) = (Vec3::new(0.0, 0.226, 0.232), 0.009);
/// See [`NOSE`].
const EYE: (Vec3, f64) = (Vec3::new(0.043, 0.247, 0.168), 0.012);
/// Each ear: its middle (on the +x side), half-size, and how far it lies back, in
/// radians. The browser's ears lie back 0.25.
const EAR: (Vec3, Vec3) = (Vec3::new(0.03, 0.345, 0.1), Vec3::new(0.022, 0.068, 0.011));
/// See [`EAR`].
const EAR_BACK: f64 = -0.25;
/// Each foreleg, from the chest to the ground, and its radius; each hind foot, lying
/// flat along the ground.
const FORELEG: [Vec3; 2] = [Vec3::new(0.035, 0.1, 0.11), Vec3::new(0.035, 0.012, 0.13)];
/// See [`FORELEG`].
const FORELEG_RADIUS: f64 = 0.014;
/// See [`FORELEG`].
const HIND_FOOT: (Vec3, Vec3) = (Vec3::new(0.07, 0.022, 0.0), Vec3::new(0.027, 0.02, 0.072));
/// The white scut: its middle and radius. Same colour as the browser's, `#efece4`.
const SCUT: (Vec3, f64) = (Vec3::new(0.0, 0.13, -0.17), 0.04);
/// See [`SCUT`].
const SCUT_WHITE: [u8; 3] = [0xef, 0xec, 0xe4];

/// A rabbit sitting on y = 0 and facing +z, its fur in the skin dye.
#[must_use]
pub(crate) fn rabbit(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let fur = Hung::on(0).dyed(Dye::Skin);
  let round = Shading::Round;

  for (at, size) in [HAUNCH, CHEST, HEAD, MUZZLE] {
    mesh.add(
      &egg(&detail, at, size, NEAR_CUTS - 1),
      &dyed_fur(),
      round,
      fur,
    );
  }

  mesh.add(
    &egg(
      &detail,
      SCUT.0,
      Vec3::new(1.0, 1.0, 1.0) * SCUT.1,
      NEAR_CUTS - 2,
    ),
    &Paint::new(SCUT_WHITE, Surface::Cloth),
    round,
    Hung::on(0),
  );

  if detail.shows(NOSE.1 * 2.0) {
    mesh.add(
      &egg(
        &detail,
        NOSE.0,
        Vec3::new(1.0, 1.0, 1.0) * NOSE.1,
        NEAR_CUTS - 2,
      ),
      &Paint::new(PINK, Surface::Plain),
      round,
      Hung::on(0),
    );
  }

  for side in [-1.0, 1.0] {
    let mirror = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);

    if detail.shows(EYE.1 * 2.0) {
      mesh.add(
        &egg(
          &detail,
          mirror(EYE.0),
          Vec3::new(1.0, 1.0, 1.0) * EYE.1,
          NEAR_CUTS - 2,
        ),
        &Paint::new(EYE_DARK, Surface::Glass),
        round,
        Hung::on(0),
      );
    }

    let ear = tilted_egg(
      &detail,
      mirror(EAR.0),
      EAR.1,
      Vec3::X,
      EAR_BACK,
      NEAR_CUTS - 1,
    );

    mesh.add(&ear, &dyed_fur(), round, Hung::on(1).dyed(Dye::Skin));
    mesh.add(
      &limb(
        &detail,
        &[
          (mirror(FORELEG[0]), FORELEG_RADIUS),
          (mirror(FORELEG[1]), FORELEG_RADIUS),
        ],
        8,
      ),
      &dyed_fur(),
      round,
      fur,
    );
    mesh.add(
      &egg(&detail, mirror(HIND_FOOT.0), HIND_FOOT.1, NEAR_CUTS - 2),
      &dyed_fur(),
      round,
      fur,
    );
  }

  mesh
}
