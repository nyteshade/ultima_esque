//! A bat on the wing.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::cone;

use super::super::bone::Bone;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, wing};

/// Where each wing is hinged to the body, on its +x side.
const SHOULDER: Vec3 = Vec3::new(0.014, 0.006, 0.02);

/// The bones of a bat: its body and its two wings, the first on its -x side. The colony
/// rule's `wing` raises one and the opposite of it the other (`ShownBat::wing`).
#[must_use]
pub(crate) fn bat_bones() -> Vec<Bone> {
  vec![
    Bone::BODY,
    Bone::from(0, Vec3::new(-SHOULDER.x, SHOULDER.y, SHOULDER.z)),
    Bone::from(0, SHOULDER),
  ]
}

/// The bat's fur and the darker skin of its wings. Same as `BAT_COLOR` of
/// `rules::wildlife`, `#17141a`, for the wings; the fur a little warmer.
const SKIN: [u8; 3] = [0x17, 0x14, 0x1a];
/// See [`SKIN`].
const FUR: [u8; 3] = [0x3a, 0x2c, 0x26];

/// The body and head: (middle, half-size); each ear a cone of (radius, height) leaning
/// out. The browser's bat is two triangles 0.2 m out; this one is a pipistrelle's
/// size, 0.25 m across the wings, with its body and head.
const BODY: (Vec3, Vec3) = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.017, 0.016, 0.034));
/// See [`BODY`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.006, 0.04), Vec3::new(0.013, 0.012, 0.014));
/// See [`BODY`].
const EAR: (Vec3, f64, f64) = (Vec3::new(0.008, 0.014, 0.04), 0.006, 0.016);
/// Each wing: span, chord at the root and tip, sweep and lift at the tip, thickness; and
/// the two finger bones that stretch it, each from the shoulder to a point on its edge.
const WING: [f64; 6] = [0.12, 0.07, 0.02, 0.04, 0.008, 0.002];
/// See [`WING`].
const FINGERS: [Vec3; 2] = [Vec3::new(0.11, 0.008, -0.02), Vec3::new(0.08, 0.004, -0.05)];
/// See [`WING`].
const FINGER_RADIUS: f64 = 0.0015;

/// A bat with its wings spread, facing +z, its middle at the origin.
#[must_use]
pub(crate) fn bat(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let fur = Paint::new(FUR, Surface::Cloth);
  let skin = Paint::new(SKIN, Surface::Plain);

  mesh.add(
    &egg(&detail, BODY.0, BODY.1, NEAR_CUTS - 2),
    &fur,
    Shading::Round,
    Hung::on(0),
  );
  mesh.add(
    &egg(&detail, HEAD.0, HEAD.1, NEAR_CUTS - 2),
    &fur,
    Shading::Round,
    Hung::on(0),
  );

  let [span, chord, tip, sweep, lift, thickness] = WING;

  for (bone, side) in [(1, -1.0), (2, 1.0)] {
    let mirror = Frame::IDENTITY.scaled(Vec3::new(side, 1.0, 1.0));
    let shoulder = Vec3::new(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);

    if detail.shows(EAR.1 * 2.0) {
      mesh.add(
        &cone(EAR.1, EAR.2, 4).placed(&mirror.moved(EAR.0.stretched(Vec3::new(side, 1.0, 1.0)))),
        &skin,
        Shading::Flat,
        Hung::on(0),
      );
    }

    mesh.add(
      &wing(span, chord, tip, sweep, lift, thickness, detail.bands(6))
        .placed(&mirror.moved(shoulder)),
      &skin,
      Shading::Soft,
      Hung::on(bone),
    );

    if detail.shows(FINGER_RADIUS * 2.0) {
      for finger in FINGERS {
        mesh.add(
          &limb(
            &detail,
            &[
              (shoulder, FINGER_RADIUS),
              (
                shoulder + finger.stretched(Vec3::new(side, 1.0, 1.0)),
                FINGER_RADIUS,
              ),
            ],
            4,
          ),
          &skin,
          Shading::Round,
          Hung::on(bone),
        );
      }
    }
  }

  mesh
}
