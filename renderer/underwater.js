// @ts-check

// What the world looks like from under the sea. `main.js` sets the haze and the light by
// these; `native/rules/src/underwater.rs` is the same rule in Rust.

/** Color of the water all around when the camera is under the sea. */
export const UNDERWATER_COLOR = '#0f5a78'

/**
 * What water does to the color of the light that passes down through it: the share of
 * its red, green and blue that is left. Water takes the red out of light, so everything
 * seen from under it is blue-green.
 */
export const SEA_TINT = Object.freeze([0.42, 0.8, 1])

/** Under the sea the water begins to hide things this close to the camera, in meters. */
export const UNDERWATER_HAZE_FROM = 0.5

/**
 * Under the sea nothing is seen further than this beyond the camera's own distance from
 * what it looks at, in meters.
 */
export const UNDERWATER_SIGHT = 34

/**
 * How far the eye sees under the sea.
 *
 * @param {number} cameraDistance - How far the camera is from what it looks at, in meters.
 * @returns {{ near: number, far: number }} Where the water begins to hide things and
 *   where it has hidden them, in meters ahead of the camera.
 */
export function underwaterHaze(cameraDistance) {
  return { near: UNDERWATER_HAZE_FROM, far: UNDERWATER_SIGHT + cameraDistance }
}
