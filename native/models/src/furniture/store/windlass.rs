//! A windlass: a drum on two posts, turned by cranks, to hoist with.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::shape::lathe;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, rope, wood};

/// Width of the windlass over its cranks, in metres.
const WIDTH: f64 = 1.5;

/// Depth of its feet, in metres: each post stands on a sole braced fore and aft.
const DEPTH: f64 = 0.7;

/// Height of the drum's axle, in metres: 0.95, the hip, where a man winds strongest.
const AXLE: f64 = 0.95;

/// Side of the posts and their soles, in metres: five-inch oak.
const POST: f64 = 0.12;

/// How far apart the two posts stand, in metres.
const BETWEEN: f64 = 0.9;

/// Radius of the drum, in metres: an eight-inch barrel, a metre and a quarter of rope
/// to the turn.
const DRUM: f64 = 0.1;

/// Sides of the drum up close.
const DRUM_SIDES: usize = 16;

/// Half the thickness of a crank's iron, in metres.
const CRANK: f64 = 0.014;

/// The throw of a crank and the length of its handle, in metres: a forearm's throw.
const THROW: (f64, f64) = (0.3, 0.2);

/// Sides of the crank's iron: square bar at every level.
const CRANK_SIDES: usize = 4;

/// Radius of the rope, in metres: inch hemp.
const ROPE: f64 = 0.013;

/// The share of the drum's length the rope is wound on.
const WOUND: f64 = 0.55;

/// How far the rope hangs down from the drum, in metres, to its hook.
const HANG: f64 = 0.5;

/// The room a windlass takes.
pub(in crate::furniture) fn windlass_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, AXLE + THROW.0 + CRANK * HANDLE)
}

/// A windlass, its drum lying east to west: two posts on braced soles, a wooden drum
/// wound with rope that hangs to an iron hook, and a crank at each end.
pub(in crate::furniture) fn windlass(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(
      &dark_wood(),
      [BETWEEN + POST, AXLE + DRUM, POST],
      Vec3::ZERO,
    );

    return;
  }

  let post_x = BETWEEN / 2.0;

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST, POST, DEPTH],
      Vec3::new(side * post_x, 0.0, 0.0),
    );
    kit.worn(
      &dark_wood(),
      [POST, AXLE + DRUM - POST, POST],
      Vec3::new(side * post_x, POST, 0.0),
    );

    for end in [-1.0, 1.0] {
      // A brace from the sole's end up to the post, half way to the axle.
      let foot = Vec3::new(side * post_x, POST, end * (DEPTH / 2.0 - POST / 2.0));
      let head = Vec3::new(side * post_x, AXLE * BRACE_TO, end * POST / 2.0);
      let lean = (head - foot).unit_or(Vec3::Y);

      kit.worn_placed(
        &dark_wood(),
        [POST * BRACE, (head - foot).length(), POST * BRACE],
        &Frame::along(lean, foot),
      );
    }

    // A crank: out along the axle, up its throw, and the handle out again. The two
    // are set a quarter turn apart, one up and one forward, so one is always pulling.
    let hub = Vec3::new(side * (post_x + POST / 2.0), AXLE, 0.0);
    let throw = if side < 0.0 { Vec3::Y } else { Vec3::Z } * THROW.0;
    let elbow = hub + Vec3::X * (side * CRANK * 2.0);

    kit.bar(&iron(), hub, elbow, CRANK, CRANK_SIDES);
    kit.bar(&iron(), elbow, elbow + throw, CRANK, CRANK_SIDES);
    kit.bar(
      &wood(),
      elbow + throw,
      elbow + throw + Vec3::X * (side * THROW.1),
      CRANK * HANDLE,
      CRANK_SIDES * 2,
    );
  }

  // The drum and its rope are turned standing, then laid on the axle.
  let laid = |length: f64| {
    Frame::IDENTITY
      .turned_about(Vec3::Z, FRAC_PI_2)
      .moved(Vec3::new(length / 2.0, AXLE, 0.0))
  };
  let drum = BETWEEN - POST;

  kit.solid(
    lathe(&[(DRUM, 0.0), (DRUM, drum)], kit.fair_sides(DRUM_SIDES)).placed(&laid(drum)),
    // The drum is turned: its grain runs along the axle.
    &kit.grained(&wood(), Vec3::X),
    Shading::Soft,
  );
  kit.solid(
    lathe(
      &[(DRUM + ROPE * 2.0, 0.0), (DRUM + ROPE * 2.0, drum * WOUND)],
      kit.fair_sides(DRUM_SIDES),
    )
    .placed(&laid(drum * WOUND)),
    &rope(),
    Shading::Soft,
  );

  let fall = Vec3::new(0.0, AXLE, DRUM + ROPE);

  kit.bar(&rope(), fall, fall - Vec3::Y * HANG, ROPE, CRANK_SIDES * 2);
  kit.bar(
    &iron(),
    fall - Vec3::Y * HANG,
    fall - Vec3::Y * (HANG + HOOK),
    CRANK,
    CRANK_SIDES,
  );
}

/// How far up toward the axle the braces meet the posts, as a share of its height.
const BRACE_TO: f64 = 0.55;

/// How thick a brace is beside a post.
const BRACE: f64 = 0.6;

/// How much thicker than its iron a crank's wooden handle is.
const HANDLE: f64 = 1.5;

/// Length of the hook at the rope's end, in metres.
const HOOK: f64 = 0.12;
