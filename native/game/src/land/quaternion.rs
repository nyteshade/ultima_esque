//! The two things done with turns kept as unit quaternions (x, y, z, w).

use models::Vec3;

/// The turn `second` after the turn `first`, as one turn: the product of the two.
#[must_use]
pub(super) fn after(second: [f64; 4], first: [f64; 4]) -> [f64; 4] {
  let ([ax, ay, az, aw], [bx, by, bz, bw]) = (second, first);

  [
    aw * bx + ax * bw + ay * bz - az * by,
    aw * by - ax * bz + ay * bw + az * bx,
    aw * bz + ax * by - ay * bx + az * bw,
    aw * bw - ax * bx - ay * by - az * bz,
  ]
}

/// The turn of `angle` radians about `axis` (one metre long), by the right-hand rule:
/// what three.js's `setFromAxisAngle` gives.
#[must_use]
pub(super) fn about(axis: Vec3, angle: f64) -> [f64; 4] {
  let (sin, cos) = (angle / 2.0).sin_cos();

  [axis.x * sin, axis.y * sin, axis.z * sin, cos]
}
