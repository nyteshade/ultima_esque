// @ts-check

import { STONE, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A high-backed throne on a step. */
export function throne(/** @type {number} */ x, /** @type {number} */ z, color = '#6a2f3f') {
  return {
    parts: [
      box(2.2, 0.3, 1.8, STONE, { x, y: 0.15, z }),
      box(1.1, 0.5, 1.0, '#b8973e', { x, y: 0.75, z }),
      box(1.1, 2.4, 0.2, '#b8973e', { x, y: 1.8, z: z - 0.45 }),
      box(0.9, 1.6, 0.06, color, { x, y: 1.9, z: z - 0.32 }),
    ],
    collider: { x, z, hw: 1.1, hd: 0.9 },
  }
}
