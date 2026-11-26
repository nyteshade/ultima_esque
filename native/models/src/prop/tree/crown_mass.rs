//! The dim inside of a crown, and the whole crown seen from far off: closed lumps of
//! leaf colour.

use rules::color::Rgb;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Mesh, Paint, Shading, Surface, Wind};
use crate::shape::lump;

/// How lumpy a mass of leaves is, as a share of its radius: enough to break a ball's
/// outline into boughs.
const LEAF_LUMPINESS: f64 = 0.32;

/// How much darker the underside of a mass of leaves is than its top. Same value as the
/// browser version's rock and crown `shade` of 0.3, a little more since a crown is
/// hollow underneath.
const UNDERSIDE_SHADE: f64 = 0.4;

/// One mass of leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mass {
  /// Its middle.
  pub(super) center: Vec3,
  /// Its radius, in metres.
  pub(super) radius: f64,
  /// Its height as a share of its width: 1 a ball, 0.3 a parasol.
  pub(super) flat: f64,
}

/// Adds closed lumps of leaf colour to `mesh`. `cuts` is how finely each is cut up
/// close; `top` is the tree's height, for the wind.
pub(super) fn add_masses(
  mesh: &mut Mesh,
  masses: &[Mass],
  color: Rgb,
  cuts: u32,
  top: f64,
  detail: Detail,
  seed: u32,
) {
  let paint = Paint::linear(color, Surface::Leaf)
    .shaded(UNDERSIDE_SHADE)
    .blown(Wind::Rising { foot: 0.0, top });

  for (at, mass) in masses.iter().enumerate() {
    let own_seed = seed.wrapping_add(u32::try_from(at).unwrap_or(0));
    let shape = lump(mass.radius, detail.cuts(cuts), LEAF_LUMPINESS, own_seed).placed(
      &Frame::IDENTITY
        .scaled(Vec3::new(1.0, mass.flat, 1.0))
        .moved(mass.center),
    );

    mesh.add(&shape, &paint, Shading::Round);
  }
}
