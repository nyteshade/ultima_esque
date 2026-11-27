//! An orchard tree guard: four stakes and rails round a young tree, to keep stock off
//! its bark.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::Kit;
use crate::landmark::palette::{POST_BROWN, RAIL_BROWN};

/// Half the side of the guard at the ground and at its top, in metres: the stakes
/// lean outward, so a browsing beast's head is kept farther off the higher it reaches.
const HALF: (f64, f64) = (0.4, 0.55);

/// Height of the stakes, in metres: 5 ft 6 in, above a cow's reach.
const HEIGHT: f64 = 1.7;

/// Side of a stake, in metres.
const STAKE: f64 = 0.07;

/// Heights of the rails, as shares of the stakes' height.
const RAILS: [f64; 4] = [0.2, 0.45, 0.7, 0.95];

/// Height and thickness of a rail, in metres.
const RAIL: (f64, f64) = (0.08, 0.025);

/// Builds the guard round the origin, where the tree stands.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stake = Paint::new(POST_BROWN, Surface::Wood);
  let rail = Paint::new(RAIL_BROWN, Surface::Wood);
  let corner = |east: f64, south: f64, share: f64| {
    let half = HALF.0 + (HALF.1 - HALF.0) * share;

    Vec3::new(east * half, HEIGHT * share, south * half)
  };
  let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

  kit.collide(Collider::rect(0.0, 0.0, HALF.0, HALF.0, HEIGHT));

  for (east, south) in corners {
    kit.beam(
      corner(east, south, 0.0),
      corner(east, south, 1.0),
      STAKE,
      STAKE,
      &stake,
    );
  }

  for share in RAILS {
    // On the horizon the guard is its four stakes.
    if kit.is_horizon() {
      break;
    }

    for at in 0..corners.len() {
      let (from, to) = (corners[at], corners[(at + 1) % corners.len()]);

      kit.beam(
        corner(from.0, from.1, share),
        corner(to.0, to.1, share),
        RAIL.1,
        RAIL.0,
        &rail,
      );
    }
  }

  kit.finish()
}
