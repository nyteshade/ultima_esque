// @ts-check

import { DARK_WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A bed with a blanket and pillow. */
export function bed(/** @type {number} */ x, /** @type {number} */ z, blanket = '#8a3b34') {
  return {
    parts: [
      box(1.2, 0.35, 2.1, DARK_WOOD, { x, y: 0.2, z, surface: 'wood' }),
      box(1.1, 0.16, 1.5, blanket, { x, y: 0.45, z: z + 0.25 }),
      box(0.8, 0.14, 0.4, '#e6dfcf', { x, y: 0.46, z: z - 0.78 }),
      box(1.2, 0.9, 0.1, DARK_WOOD, { x, y: 0.45, z: z - 1.05, surface: 'wood' }),
    ],
    collider: { x, z, hw: 0.6, hd: 1.05 },
  }
}
