//! A bird on the wing: a crow inland, a gull by the sea, by its dye.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::cone;

use super::super::bone::Bone;
use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, wing};
use super::paints::{EYE_DARK, dyed_fur};

/// Where each wing is hinged to the body, on its +x side, in metres from the bird's
/// middle.
const SHOULDER: Vec3 = Vec3::new(0.035, 0.012, 0.03);

/// The bones of a bird: its body and its two wings, the first on its -x side. The flock
/// rule's `flap` raises the +x wing and the opposite of it the other (`ShownBird::flap`).
#[must_use]
pub(crate) fn bird_bones() -> Vec<Bone> {
  vec![
    Bone::BODY,
    Bone::from(0, Vec3::new(-SHOULDER.x, SHOULDER.y, SHOULDER.z)),
    Bone::from(0, SHOULDER),
  ]
}

/// The body, the head and the beak: (middle, half-size), the beak a cone of (radius,
/// length). The browser's bird is a cone 0.36 m long with wings of 0.62 m; this one is a
/// crow's or a gull's 0.4 m with a span of 1.2 m.
const BODY: (Vec3, Vec3) = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.05, 0.048, 0.14));
/// See [`BODY`].
const HEAD: (Vec3, Vec3) = (Vec3::new(0.0, 0.022, 0.15), Vec3::new(0.034, 0.034, 0.042));
/// See [`BODY`].
const BEAK: (Vec3, f64, f64) = (Vec3::new(0.0, 0.016, 0.18), 0.011, 0.055);
/// The horn of a beak.
const BEAK_HORN: [u8; 3] = [0x4a, 0x40, 0x32];
/// Each eye: its middle on the +x side and radius.
const EYE: (Vec3, f64) = (Vec3::new(0.026, 0.034, 0.168), 0.006);
/// The tail: span, length at the root and at its spread end, and where it starts.
const TAIL: (f64, f64, f64, Vec3) = (0.16, 0.06, 0.12, Vec3::new(0.0, 0.0, -0.12));
/// Each wing: span, chord at the root and the tip, sweep and lift at the tip, thickness.
const WING: [f64; 6] = [0.56, 0.17, 0.05, 0.12, 0.03, 0.012];

/// Squares a wing is cut into along its span, up close.
const WING_CUTS: usize = 8;

/// A bird with its wings spread level, facing +z, its middle at the origin; its feathers
/// in the skin dye.
#[must_use]
pub(crate) fn bird(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();
  let plumage = Hung::on(0).dyed(Dye::Skin);
  let round = Shading::Round;

  mesh.add(
    &egg(&detail, BODY.0, BODY.1, NEAR_CUTS - 1),
    &dyed_fur(),
    round,
    plumage,
  );
  mesh.add(
    &egg(&detail, HEAD.0, HEAD.1, NEAR_CUTS - 1),
    &dyed_fur(),
    round,
    plumage,
  );
  mesh.add(
    &cone(BEAK.1, BEAK.2, detail.sides(8)).placed(
      &Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(BEAK.0),
    ),
    &Paint::new(BEAK_HORN, Surface::Plain),
    Shading::Soft,
    Hung::on(0),
  );

  let (tail_span, root_chord, end_chord, tail_at) = TAIL;
  // A wing laid along -z is a tail: its "span" runs back from the body.
  let tail = wing(tail_span, root_chord, end_chord, 0.0, 0.0, WING[5], 3).placed(
    &Frame::IDENTITY
      .turned_about(Vec3::Y, FRAC_PI_2)
      .moved(tail_at),
  );

  mesh.add(&tail, &dyed_fur(), Shading::Soft, plumage);

  let [span, chord, tip, sweep, lift, thickness] = WING;

  for (bone, side) in [(1, -1.0), (2, 1.0)] {
    let shoulder = Vec3::new(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);
    let shape = wing(
      span,
      chord,
      tip,
      sweep,
      lift,
      thickness,
      detail.bands(WING_CUTS),
    )
    .placed(
      &Frame::IDENTITY
        .scaled(Vec3::new(side, 1.0, 1.0))
        .moved(shoulder),
    );

    mesh.add(
      &shape,
      &dyed_fur(),
      Shading::Soft,
      Hung::on(bone).dyed(Dye::Skin),
    );

    if detail.shows(EYE.1 * 2.0) {
      mesh.add(
        &egg(
          &detail,
          Vec3::new(EYE.0.x * side, EYE.0.y, EYE.0.z),
          Vec3::new(1.0, 1.0, 1.0) * EYE.1,
          NEAR_CUTS - 2,
        ),
        &Paint::new(EYE_DARK, Surface::Glass),
        round,
        Hung::on(0),
      );
    }
  }

  mesh
}
