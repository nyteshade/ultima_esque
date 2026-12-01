//! How tall and how wide the view is, for a picture of a given shape.

use std::f64::consts::PI;

use world::js_number::tan;

/// The view's vertical field on a picture at least [`WIDEST_KEPT_FROM`] wide for its
/// height, in degrees. Same value as the `PerspectiveCamera(45, …)` in camera.js.
pub const FIELD_OF_VIEW_DEGREES: f64 = 45.0;

/// The narrowest picture, as its width over its height, that keeps the view
/// [`FIELD_OF_VIEW_DEGREES`] tall: 3:2. A narrower picture keeps the width this one shows,
/// 64 degrees, and is shown more from top to bottom instead. Held 45 degrees tall, a
/// screen nearly as tall as it is wide (16 by 18) showed 41 degrees across, so that indoors,
/// with the camera close behind the avatar, a room was a narrow slot. Every picture as wide
/// as the M3 Max's own screen (3456 by 2234, 1.55) or wider is as it was.
pub const WIDEST_KEPT_FROM: f64 = 1.5;

/// The most the view is opened up and down, as the tangent of half its height: a quarter
/// turn from top to bottom, past which a tall picture shows more stretched edge than view.
const TALLEST_HALF_TANGENT: f64 = 1.0;

/// Halves of a field either side of the line of sight. Same value as `camera.fov / 2`.
const HALVES: f64 = 2.0;

/// Degrees in half a turn: `THREE.MathUtils.degToRad` multiplies by pi over this.
const DEGREES_PER_PI: f64 = 180.0;

/// The tangent of half the angle the view spans from top to bottom, for a picture whose
/// width over its height is `aspect`: [`FIELD_OF_VIEW_DEGREES`] while the picture is at
/// least [`WIDEST_KEPT_FROM`] wide, and tall enough to keep that width when it is not.
#[must_use]
pub fn half_height_tangent(aspect: f64) -> f64 {
  // Worked out as three.js does, so the camera's numbers are the browser version's.
  let stock = tan(FIELD_OF_VIEW_DEGREES / HALVES * (PI / DEGREES_PER_PI));

  if aspect >= WIDEST_KEPT_FROM || aspect <= 0.0 || !aspect.is_finite() {
    stock
  } else {
    (stock * WIDEST_KEPT_FROM / aspect).min(TALLEST_HALF_TANGENT)
  }
}

/// The angle the view spans from top to bottom, in radians, for a picture whose width over
/// its height is `aspect` ([`half_height_tangent`]).
#[must_use]
pub fn field_of_view_radians(aspect: f64) -> f64 {
  if aspect >= WIDEST_KEPT_FROM || aspect <= 0.0 || !aspect.is_finite() {
    FIELD_OF_VIEW_DEGREES.to_radians()
  } else {
    HALVES * half_height_tangent(aspect).atan()
  }
}
