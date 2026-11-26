// @ts-check

import { DARK_WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A banner hanging high on a wall. */
export function banner(/** @type {number} */ x, /** @type {number} */ z, color = '#6a2f3f') {
  return {
    parts: [
      box(1.3, 0.08, 0.08, DARK_WOOD, { x, y: 4.2, z }),
      box(1.1, 2.2, 0.04, color, { x, y: 3.05, z }),
    ],
  }
}
