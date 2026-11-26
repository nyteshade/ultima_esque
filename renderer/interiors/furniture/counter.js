// @ts-check

import { DARK_WOOD, WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A serving counter: a long panelled front under a broad top, with mugs standing on it.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {number} [w] - Length along x, in meters.
 * @returns {Item} The counter.
 */
export function counter(x, z, w = 5) {
  const mugs = [-0.36, -0.1, 0.22, 0.4].map((along, index) =>
    box(0.11, 0.14, 0.11, index % 2 === 0 ? '#8a8378' : '#6b4a2e', {
      x: x + along * w, y: 1.19, z: z + (index % 2 === 0 ? 0.12 : -0.1),
    }))

  return {
    parts: [
      box(w, 1.0, 0.7, DARK_WOOD, { x, y: 0.5, z, surface: 'wood', repeat: w / 2 }),
      box(w + 0.2, 0.1, 0.95, WOOD, { x, y: 1.07, z, surface: 'wood', swap: true, repeat: w / 2 }),
      ...mugs,
    ],
    collider: { x, z, hw: w / 2 + 0.1, hd: 0.48 },
  }
}
