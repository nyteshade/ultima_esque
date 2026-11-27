//! A hitching rail: a round rail between two posts, with rings to tie a horse to.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::torus;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{IRON, POST_BROWN, RAIL_BROWN};

/// Length of the rail between the posts' middles, in metres: room for two horses tied
/// side by side.
const SPAN: f64 = 2.2;

/// Side of a post and its height, in metres. A horse is tied at the height of its
/// withers or a little under, so its rope cannot foul a foreleg: a rail at 1.05 m.
const POST: (f64, f64) = (0.15, 1.2);

/// Height of the rail's middle, in metres.
const RAIL_AT: f64 = 1.05;

/// Radius of the rail, in metres: a peeled pole a horse cannot chew through in a day.
const RAIL: f64 = 0.05;

/// How far the rail stands out past each post, in metres.
const OVERHANG: f64 = 0.12;

/// Radius of a tying ring and of its iron, in metres.
const RING: (f64, f64) = (0.045, 0.007);

/// Height of the rings' staples on the posts, in metres.
const RING_AT: f64 = 0.8;

/// Radius and length of the oak peg that pins the rail in each post, in metres.
const PEG: (f64, f64) = (0.012, 0.2);

/// Builds the hitching rail, running along x.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let rail = Paint::new(RAIL_BROWN, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let reach = SPAN / 2.0 + POST.0 / 2.0 + OVERHANG;

  kit.collide(Collider::rect(0.0, 0.0, reach, POST.0 / 2.0, POST.1));

  for side in [-1.0, 1.0] {
    let foot = Vec3::X * (side * SPAN / 2.0);

    kit.timber_at([POST.0, POST.1, POST.0], foot, &post);

    if kit.shows(RING.0 * 2.0) {
      let frame = Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(foot + Vec3::new(0.0, RING_AT - RING.0, POST.0 / 2.0 + RING.1));

      kit.place(
        torus(
          RING.0,
          RING.1,
          kit.sides(ROUND_SIDES),
          kit.sides(THIN_SIDES),
        ),
        &frame,
        &iron,
        Shading::Soft,
      );
      kit.rod(
        (
          foot + Vec3::new(0.0, RAIL_AT + POST.0 / 2.0 - PEG.1 / 2.0, -PEG.1 / 2.0),
          PEG.0,
        ),
        (
          foot + Vec3::new(0.0, RAIL_AT + POST.0 / 2.0 - PEG.1 / 2.0, PEG.1 / 2.0),
          PEG.0,
        ),
        THIN_SIDES,
        &rail,
      );
    }
  }

  kit.rod(
    (Vec3::new(-reach, RAIL_AT, 0.0), RAIL),
    (Vec3::new(reach, RAIL_AT, 0.0), RAIL),
    ROUND_SIDES,
    &rail,
  );
  kit.finish()
}
