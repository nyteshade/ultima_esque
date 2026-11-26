// @ts-check

import { box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A treasure chest with a gilded lid, which glows: what waits at the bottom of a dungeon.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @returns {Item} The chest.
 */
export function chest(x, z) {
  return {
    parts: [
      box(1.4, 0.8, 0.9, '#7a5a3a', { x, y: 0.4, z, surface: 'bark' }),
      box(1.5, 0.25, 1.0, '#d9a441', { x, y: 0.92, z }),
    ],
    collider: { x, z, hw: 0.7, hd: 0.45 },
    light: { x, y: 1.8, z, color: '#ffd67a', power: 8 },
  }
}
