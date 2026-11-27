//! A four-footed animal's legs: forearm or thigh on the upper bone, cannon, fetlock,
//! pastern and hoof on the lower.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::frustum;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb};
use super::bones::{FORELEGS, LOWER, UPPER, leg_top};
use super::build::Build;
use super::coat::{coat, dark};

/// The half-width of the cattle the leg measures below are given for, in metres
/// (`CATTLE.half_width`): a slighter animal's legs are thinner in proportion.
const CATTLE_HALF_WIDTH: f64 = 0.3;
/// The height at the shoulder of the same cattle: a shorter animal's hooves and fetlocks
/// are lower in proportion.
const CATTLE_WITHERS: f64 = 1.3;

/// Thickness down a foreleg's upper part, as radii in metres for cattle: where it leaves
/// the body, the forearm's muscle and the knee.
const FOREARM: [f64; 3] = [0.115, 0.085, 0.06];
/// The same for a hind leg's thigh, heavier, to the hock; and how far behind the hip the
/// hock stands.
const THIGH: [f64; 3] = [0.15, 0.1, 0.056];
/// See [`THIGH`].
const HOCK_BACK: f64 = 0.07;
/// Where the thickness of the upper part is taken: how far into the body it starts, as
/// a share of the body's half-depth above its middle line, and how far down the forearm's
/// muscle is, as a share of the upper part.
const UPPER_FROM: f64 = 0.15;
/// See [`UPPER_FROM`].
const MUSCLE_AT: f64 = 0.45;

/// The lower leg of cattle: radius of the cannon at the knee, the fetlock's round and its
/// height, the pastern's radius, and the hoof's radius at the ground, at its top, and its
/// height.
const CANNON: f64 = 0.044;
/// See [`CANNON`].
const FETLOCK: (f64, f64) = (0.047, 0.13);
/// See [`CANNON`].
const PASTERN: f64 = 0.036;
/// See [`CANNON`].
const HOOF: (f64, f64, f64) = (0.05, 0.04, 0.075);

/// A fleece reaches down a sheep's legs to this share of their upper part, thicker by
/// this much.
const FLEECE_THICKER: f64 = 1.5;

/// Sides round a leg up close.
const LEG_SIDES: usize = 14;

/// All four legs.
pub(super) fn add_legs(mesh: &mut LifeMesh, detail: &Detail, build: &Build) {
  let thin = build.half_width / CATTLE_HALF_WIDTH;
  let low = build.withers / CATTLE_WITHERS;
  let knee_y = build.knee_height();

  for (leg, (&upper, &lower)) in UPPER.iter().zip(&LOWER).enumerate() {
    let fore = FORELEGS[leg];
    let top = leg_top(build, leg);
    let start = top + Vec3::new(0.0, build.half_depth * UPPER_FROM, 0.0);
    let back = if fore { 0.0 } else { HOCK_BACK * low };
    let knee = Vec3::new(top.x, knee_y, top.z - back);
    let radii = if fore { FOREARM } else { THIGH };
    let fleece = if build.fleece { FLEECE_THICKER } else { 1.0 };
    let muscle = start.lerp(knee, MUSCLE_AT) - Vec3::new(0.0, 0.0, back * MUSCLE_AT);

    mesh.add(
      &limb(
        detail,
        &[
          (start, radii[0] * thin * fleece),
          (muscle, radii[1] * thin * fleece),
          (knee, radii[2] * thin),
        ],
        LEG_SIDES,
      ),
      &coat(),
      Shading::Round,
      Hung::on(upper).dyed(Dye::Skin),
    );

    let lower_paint = if build.fleece { dark() } else { coat() };
    let lower_hung = if build.fleece {
      Hung::on(lower)
    } else {
      Hung::on(lower).dyed(Dye::Skin)
    };
    let (fetlock_radius, fetlock_height) = FETLOCK;
    let fetlock = Vec3::new(knee.x, fetlock_height * low, knee.z + back * 0.2);
    let (hoof_foot, hoof_top, hoof_height) = HOOF;
    let pastern_foot = Vec3::new(fetlock.x, hoof_height * low, fetlock.z + 0.02 * low);

    mesh.add(
      &egg(
        detail,
        knee,
        Vec3::new(radii[2], radii[2], radii[2]) * (thin * 1.05),
        NEAR_CUTS - 2,
      ),
      &lower_paint,
      Shading::Round,
      lower_hung,
    );
    mesh.add(
      &limb(
        detail,
        &[
          (knee, CANNON * thin),
          (fetlock, CANNON * thin * 0.9),
          (pastern_foot, PASTERN * thin),
        ],
        LEG_SIDES,
      ),
      &lower_paint,
      Shading::Round,
      lower_hung,
    );
    mesh.add(
      &egg(
        detail,
        fetlock,
        Vec3::new(fetlock_radius, fetlock_radius * 1.1, fetlock_radius) * thin,
        NEAR_CUTS - 2,
      ),
      &lower_paint,
      Shading::Round,
      lower_hung,
    );
    mesh.add(
      &frustum(
        hoof_foot * thin,
        hoof_top * thin,
        hoof_height * low,
        detail.sides(LEG_SIDES),
      )
      .moved(Vec3::new(pastern_foot.x, 0.0, pastern_foot.z)),
      &dark(),
      Shading::Soft,
      Hung::on(lower),
    );
  }
}
