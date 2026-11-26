// @ts-check

import { box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A stone tomb with a heavy lid. */
export function tomb(/** @type {number} */ x, /** @type {number} */ z) {
  return {
    parts: [
      box(1.1, 0.7, 2.3, '#8a857b', { x, y: 0.35, z, surface: 'masonry', swap: true }),
      box(1.25, 0.16, 2.45, '#9a958b', { x, y: 0.78, z, surface: 'stone' }),
      box(0.5, 0.05, 1.4, '#7d786f', { x, y: 0.88, z }),
    ],
    collider: { x, z, hw: 0.62, hd: 1.22 },
  }
}
