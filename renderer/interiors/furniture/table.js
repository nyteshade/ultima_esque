// @ts-check

import { DARK_WOOD, WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A table: a top on four legs. */
export function table(/** @type {number} */ x, /** @type {number} */ z, w = 2.4, d = 1.1) {
  const legs = [-1, 1].flatMap((sx) => [-1, 1].map((sz) =>
    box(0.12, 0.8, 0.12, DARK_WOOD, {
      x: x + sx * (w / 2 - 0.15),
      y: 0.4,
      z: z + sz * (d / 2 - 0.15),
    })))

  return {
    parts: [
      box(w, 0.1, d, WOOD, { x, y: 0.85, z, surface: 'wood', swap: w > d, repeat: 2 }),
      ...legs,
    ],
    collider: { x, z, hw: w / 2, hd: d / 2 },
  }
}
