// @ts-check

import { DARK_WOOD, WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A bench. */
export function bench(/** @type {number} */ x, /** @type {number} */ z, w = 2.2) {
  return {
    parts: [
      box(w, 0.08, 0.4, WOOD, { x, y: 0.48, z, surface: 'wood', swap: true }),
      box(0.1, 0.48, 0.36, DARK_WOOD, { x: x - w / 2 + 0.2, y: 0.24, z }),
      box(0.1, 0.48, 0.36, DARK_WOOD, { x: x + w / 2 - 0.2, y: 0.24, z }),
    ],
    collider: { x, z, hw: w / 2, hd: 0.2 },
  }
}
