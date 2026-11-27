//! The bones of a four-footed animal and where each stands at rest.

use crate::math::Vec3;

use super::super::bone::Bone;
use super::build::Build;

/// The body, which every other bone hangs from.
pub(super) const BODY: usize = 0;
/// The neck, which carries the head and is lowered to graze.
pub(super) const NECK: usize = 1;
/// The upper part of each leg, from the shoulder or hip to the knee or hock, in the
/// order the herd rule numbers the legs: fore on the -x side, fore on the +x side, hind
/// on the -x side, hind on the +x side (the browser grazer's `legs`).
pub(super) const UPPER: [usize; 4] = [2, 3, 4, 5];
/// The lower part of each leg, from the knee or hock to the hoof, hung from its upper
/// part.
pub(super) const LOWER: [usize; 4] = [6, 7, 8, 9];
/// The tail.
pub(super) const TAIL: usize = 10;

/// Which side each leg is on, in the order of [`UPPER`].
pub(super) const LEG_SIDES: [f64; 4] = [-1.0, 1.0, -1.0, 1.0];

/// Whether each leg is a foreleg, in the order of [`UPPER`].
pub(super) const FORELEGS: [bool; 4] = [true, true, false, false];

/// The neck's hinge is this share of the body's half-depth above its middle line, at the
/// front of the shoulders.
const NECK_UP: f64 = 0.55;
/// See [`NECK_UP`]: this share of the body's length forward of its middle.
const NECK_FORWARD: f64 = 0.42;

/// The tail's root is this share of the body's half-depth above its middle line, at the
/// rump.
const TAIL_UP: f64 = 0.6;
/// See [`TAIL_UP`]: this share of the body's length behind its middle.
const TAIL_BACK: f64 = 0.48;

/// Where the neck's hinge is at rest, in the animal's own space.
pub(super) fn neck_pivot(build: &Build) -> Vec3 {
  Vec3::new(
    0.0,
    build.body_height() + build.half_depth * NECK_UP,
    build.length * NECK_FORWARD,
  )
}

/// Where the tail's root is at rest.
pub(super) fn tail_root(build: &Build) -> Vec3 {
  Vec3::new(
    0.0,
    build.body_height() + build.half_depth * TAIL_UP,
    -build.length * TAIL_BACK,
  )
}

/// Where the top of each leg is at rest: its shoulder or hip joint, on the body's middle
/// line.
pub(super) fn leg_top(build: &Build, leg: usize) -> Vec3 {
  let (fore, hind) = build.leg_reach();
  let side = LEG_SIDES.get(leg).copied().unwrap_or(1.0);
  let reach = if FORELEGS.get(leg).copied().unwrap_or(false) {
    fore
  } else {
    hind
  };

  Vec3::new(side * build.leg_out, build.body_height(), reach)
}

/// The bones of an animal built to `build`.
pub(super) fn quadruped_bones(build: &Build) -> Vec<Bone> {
  let mut bones = vec![Bone::BODY, Bone::from(BODY, neck_pivot(build))];
  let knee_drop = Vec3::new(0.0, build.knee_height() - build.body_height(), 0.0);

  bones.extend((0..UPPER.len()).map(|leg| Bone::from(BODY, leg_top(build, leg))));
  bones.extend(UPPER.iter().map(|&upper| Bone::from(upper, knee_drop)));
  bones.push(Bone::from(BODY, tail_root(build)));

  bones
}
