// @ts-check

import { box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A rug. It lies flat and doesn't block anyone. */
export function rug(
  /** @type {number} */ x, /** @type {number} */ z,
  /** @type {number} */ w, /** @type {number} */ d, color = '#7a2f33',
) {
  return {
    parts: [
      box(w, 0.03, d, color, { x, y: 0.055, z }),
      box(w * 0.86, 0.035, d * 0.92, '#c9a24a', { x, y: 0.056, z }),
      box(w * 0.78, 0.04, d * 0.88, color, { x, y: 0.057, z }),
    ],
  }
}
