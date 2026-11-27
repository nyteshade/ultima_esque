// @ts-check

// The plain rule of the shadows clouds throw on the land: how dark, how far from under
// the cloud, and how soft at the edge. `cloud-shade.js` applies it on the GPU.
// `native/rules/src/weather/cloud_shadow.rs` is the same rule in Rust.

import { smoothstep } from '../../shared/noise.mjs'

/** A cloud's shadow goes from none to full over this much thickness above the cloud's edge. */
export const SHADOW_SOFT_EDGE = 0.08

/** How much of the sunlight a cloud's shadow takes at full day under a clear sky. */
export const SHADOW_DARKEST = 0.5

/**
 * How much of that an overcast takes away again: under a solid gray sky no single shadow
 * can be told from the gloom.
 */
export const SHADOW_LOST_TO_GRAY = 0.85

/**
 * The lowest the light is taken to stand, as the upward part of its unit direction, when
 * working out how far a shadow is thrown. Without it the shadows of a setting sun would
 * be thrown to the horizon and beyond.
 */
export const SHADOW_LOWEST_LIGHT = 0.3

/**
 * How dark the shadow of a cloud is.
 *
 * @param {number} day - How much it is day, 0–1.
 * @param {number} gray - How overcast the sky is, 0–1.
 * @returns {number} The share of sunlight a full shadow takes, 0–1.
 */
export function cloudShadowStrength(day, gray) {
  return SHADOW_DARKEST * day * (1 - gray * SHADOW_LOST_TO_GRAY)
}

/**
 * How far a cloud's shadow falls from the point right under the cloud, for each meter the
 * cloud stands above the point it shades: the line from the point toward the light meets
 * the cloud layer that far across the ground. A point on a hill is nearer the layer than
 * one on the shore, so the shadow on it lies nearer under its cloud.
 *
 * @param {number} x - The unit direction toward the light: its part east.
 * @param {number} y - Its part upward.
 * @param {number} z - Its part south.
 * @returns {[number, number]} Meters east and south, for each meter of height.
 */
export function cloudShadowReach(x, y, z) {
  const lowest = Math.max(SHADOW_LOWEST_LIGHT, y)

  return [x / lowest, z / lowest]
}

/**
 * How far a cloud's shadow falls from the point right under it. Runs on the GPU in
 * `cloud-shade.js`, from the reach of `cloudShadowReach` and the point's own height; this
 * is the same figures in plain arithmetic.
 *
 * @param {number} x - The unit direction toward the light: its part east.
 * @param {number} y - Its part upward.
 * @param {number} z - Its part south.
 * @param {number} above - How far the cloud layer stands above the point, in meters. A
 *   point at or above the layer has no cloud over it, and nothing shades it.
 * @returns {[number, number]} What to add to the point, in meters east and south, to find
 *   the point under the cloud that shades it.
 */
export function cloudShadowOffset(x, y, z, above) {
  const [east, south] = cloudShadowReach(x, y, z)

  return [east * above, south * above]
}

/**
 * How much sunlight reaches a point on the ground: a multiplier for a material's color.
 * Runs on the GPU in `cloud-shade.js`; this is the same figures in plain arithmetic.
 *
 * @param {number} edge - How thick cloud must be to show, from `cloudEdgeFor`.
 * @param {number} thick - How thick the cloud map is over the point, 0–1.
 * @param {number} strength - How dark a shadow is, from `cloudShadowStrength`.
 * @returns {number} 1 in the open down to `1 - strength` under cloud.
 */
export function cloudShadowLight(edge, thick, strength) {
  return 1 - smoothstep(edge, edge + SHADOW_SOFT_EDGE, thick) * strength
}
