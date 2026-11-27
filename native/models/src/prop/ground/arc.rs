//! The curve a blade, a frond or a stem follows as it leans and droops.

use crate::math::Vec3;
use crate::number::real;

/// A curve that leaves the ground leaning and bends further as it goes: the line of a
/// blade of grass or the midrib of a frond. It lies in the upright plane through `out`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Arc {
  /// Where it starts, in metres.
  pub(super) root: Vec3,
  /// The level direction it leans toward, one metre long.
  pub(super) out: Vec3,
  /// Its length along the curve, in metres.
  pub(super) length: f64,
  /// How far from upright it leans at its root, in radians.
  pub(super) lean: f64,
  /// How much further from upright it has turned by its tip, in radians.
  pub(super) bend: f64,
}

/// One point along an [`Arc`], with the directions a grower builds across it by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ArcPoint {
  /// Where the point is, in metres.
  pub(super) at: Vec3,
  /// The way the curve is heading here, one metre long.
  pub(super) along: Vec3,
  /// Square to the curve in its own plane, on its upper side, one metre long.
  pub(super) over: Vec3,
  /// Square to the curve's plane, level, one metre long: the way a blade is wide.
  pub(super) across: Vec3,
  /// How far along the curve the point is, 0 at the root to 1 at the tip.
  pub(super) share: f64,
}

impl Arc {
  /// A straight line from `root`, `length` metres along `direction` (one metre long): a
  /// bristle, a spine, a twig's last joint.
  pub(super) fn toward(root: Vec3, direction: Vec3, length: f64) -> Self {
    let level = Vec3::new(direction.x, 0.0, direction.z);

    Self {
      root,
      out: level.unit_or(Vec3::X),
      length,
      lean: level.length().atan2(direction.y),
      bend: 0.0,
    }
  }

  /// The curve as `steps` equal steps: `steps + 1` points from root to tip. At least one
  /// step.
  pub(super) fn points(&self, steps: usize) -> Vec<ArcPoint> {
    let steps = steps.max(1);
    let stride = self.length / real(steps);
    let across = Vec3::Y.cross(self.out).unit_or(Vec3::X);
    let heading = |share: f64| {
      let angle = self.lean + self.bend * share;

      (
        Vec3::Y * angle.cos() + self.out * angle.sin(),
        Vec3::Y * angle.sin() - self.out * angle.cos(),
      )
    };
    let mut at = self.root;

    (0..=steps)
      .map(|step| {
        let share = real(step) / real(steps);
        let (along, over) = heading(share);
        let point = ArcPoint {
          at,
          along,
          over,
          across,
          share,
        };

        // Step on along the heading half way to the next point, as a chord of the curve.
        at = at + heading(share + 1.0 / real(steps) / 2.0).0 * stride;
        point
      })
      .collect()
  }
}
