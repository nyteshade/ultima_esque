//! A butterfly by day and a firefly by night.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};

use super::super::bone::Bone;
use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, wing};
use super::paints::dyed_fur;

/// The bones of a butterfly: its body and its two pairs of wings, the first on its -x
/// side, which beat as it flies.
#[must_use]
pub(crate) fn butterfly_bones() -> Vec<Bone> {
  vec![
    Bone::BODY,
    Bone::from(0, Vec3::ZERO),
    Bone::from(0, Vec3::ZERO),
  ]
}

/// The bones of a firefly: its body alone.
#[must_use]
pub(crate) fn firefly_bones() -> Vec<Bone> {
  vec![Bone::BODY]
}

/// A butterfly's body: from its tail to its head, and its radius. The browser's insect
/// is a flat card of two wings; this one is a body with a fore and a hind wing each side,
/// 6 cm across, a small tortoiseshell's size.
const BODY: [(Vec3, f64); 2] = [
  (Vec3::new(0.0, 0.0, -0.012), 0.002),
  (Vec3::new(0.0, 0.0, 0.01), 0.0025),
];
/// The body's dark.
const DARK: [u8; 3] = [0x2a, 0x22, 0x1c];
/// Each forewing and hindwing: span, chord at the root and the tip, sweep, and how far
/// forward or back of the body's middle it is hinged.
const FOREWING: ([f64; 4], f64) = ([0.032, 0.012, 0.02, -0.006], 0.004);
/// See [`FOREWING`].
const HINDWING: ([f64; 4], f64) = ([0.024, 0.014, 0.014, 0.008], -0.008);
/// Thickness of a wing.
const WING_THICKNESS: f64 = 0.0006;

/// A firefly's lantern: the glowing end of its body, and the body ahead of it.
const LANTERN: (Vec3, Vec3) = (
  Vec3::new(0.0, 0.0, -0.004),
  Vec3::new(0.0035, 0.0035, 0.005),
);
/// See [`LANTERN`].
const THORAX: (Vec3, Vec3) = (Vec3::new(0.0, 0.0, 0.005), Vec3::new(0.0025, 0.0025, 0.004));
/// The pale green-yellow of a firefly's light. Same value as `GLOW_COLOR` of
/// `rules::wildlife`.
const GLOW: [u8; 3] = [0xd8, 0xff, 0x7a];

/// A butterfly with its wings spread, facing +z, its middle at the origin; its wings in
/// the skin dye.
#[must_use]
pub(crate) fn butterfly(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  mesh.add(
    &limb(&detail, &BODY, 6),
    &Paint::new(DARK, Surface::Cloth),
    Shading::Round,
    Hung::on(0),
  );

  for (bone, side) in [(1, -1.0), (2, 1.0)] {
    for ([span, chord, tip, sweep], forward) in [FOREWING, HINDWING] {
      mesh.add(
        &wing(span, chord, tip, sweep, 0.0, WING_THICKNESS, 2).placed(
          &Frame::IDENTITY
            .scaled(Vec3::new(side, 1.0, 1.0))
            .moved(Vec3::new(0.0, 0.0, forward)),
        ),
        &dyed_fur(),
        Shading::Flat,
        Hung::on(bone).dyed(Dye::Skin),
      );
    }
  }

  mesh
}

/// A firefly, its middle at the origin: its lantern glows with the accent's strength.
#[must_use]
pub(crate) fn firefly(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  mesh.add(
    &egg(&detail, LANTERN.0, LANTERN.1, NEAR_CUTS - 2),
    &Paint::new(GLOW, Surface::Glow),
    Shading::Round,
    Hung::on(0),
  );
  mesh.add(
    &egg(&detail, THORAX.0, THORAX.1, NEAR_CUTS - 2),
    &Paint::new(DARK, Surface::Cloth),
    Shading::Round,
    Hung::on(0),
  );

  mesh
}
