// @ts-check

// How tall and how wide the view is, for a picture of a given shape.
// `native/rules/src/camera_rig/view_field.rs` is the same rule in Rust.

/** The view's vertical field on a picture at least `WIDEST_KEPT_FROM` wide, in degrees. */
export const FIELD_OF_VIEW_DEGREES = 45

/**
 * The narrowest picture, as its width over its height, that keeps the view
 * `FIELD_OF_VIEW_DEGREES` tall: 3:2. A narrower picture keeps the width this one shows, 64
 * degrees, and is shown more from top to bottom instead. Held 45 degrees tall, a screen
 * nearly as tall as it is wide showed 41 degrees across, and indoors a room was a slot.
 */
export const WIDEST_KEPT_FROM = 1.5

/** The most the view is opened up and down, as the tangent of half its height. */
const TALLEST_HALF_TANGENT = 1

/**
 * The tangent of half the angle the view spans from top to bottom.
 *
 * @param {number} aspect - The picture's width over its height.
 * @returns {number} The tangent.
 */
export function halfHeightTangent(aspect) {
  const stock = Math.tan(FIELD_OF_VIEW_DEGREES / 2 * (Math.PI / 180))

  if (aspect >= WIDEST_KEPT_FROM || !(aspect > 0) || !Number.isFinite(aspect)) {
    return stock
  }

  return Math.min(stock * WIDEST_KEPT_FROM / aspect, TALLEST_HALF_TANGENT)
}

/**
 * The angle the view spans from top to bottom, in degrees, as three.js's `fov` takes it.
 *
 * @param {number} aspect - The picture's width over its height.
 * @returns {number} The angle.
 */
export function fieldOfViewDegrees(aspect) {
  if (aspect >= WIDEST_KEPT_FROM || !(aspect > 0) || !Number.isFinite(aspect)) {
    return FIELD_OF_VIEW_DEGREES
  }

  return 2 * Math.atan(halfHeightTangent(aspect)) * (180 / Math.PI)
}
