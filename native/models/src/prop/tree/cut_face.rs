//! The sawn end of a log or the top of a stump, with its growth rings.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::shape::cylinder;

use super::palette::{CUT_WOOD, RING_WOOD};

/// The rings drawn on a cut face, each as (radius as a share of the face's, how far it
/// stands proud of the face in metres, whether it is the darker late wood). Each ring
/// is a thin disc laid on the one before; a few millimetres keeps them from fighting
/// for the same depth without showing as steps.
const RINGS: [(f64, f64, bool); 4] = [
  (0.94, 0.004, false),
  (0.7, 0.007, true),
  (0.48, 0.010, false),
  (0.2, 0.013, true),
];

/// How many sides a cut face has up close. Same as the trunk it ends.
const FACE_SIDES: usize = 28;

/// How deep each disc is set into the wood behind the face, in metres, so that it is a
/// closed solid of its own.
const SET_IN: f64 = 0.02;

/// Adds a cut face to `mesh`: discs of pale and dark wood centred on `center`, facing
/// along `facing` (one metre long), `radius` metres across the bark. Rings too small to
/// see at this level are left out; the outermost always shows.
pub(super) fn add_cut_face(
  mesh: &mut Mesh,
  center: Vec3,
  facing: Vec3,
  radius: f64,
  detail: Detail,
) {
  for (at, &(share, proud, dark)) in RINGS.iter().enumerate() {
    if at > 0 && !detail.shows(radius * share) {
      continue;
    }

    let paint = Paint::new(if dark { RING_WOOD } else { CUT_WOOD }, Surface::Wood);
    let disc = cylinder(radius * share, SET_IN + proud, detail.sides(FACE_SIDES))
      .placed(&Frame::along(facing, center - facing * SET_IN));

    mesh.add(&disc, &paint, Shading::Soft);
  }
}
