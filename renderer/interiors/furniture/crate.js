// @ts-check

import { box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A crate. */
export function crate(/** @type {number} */ x, /** @type {number} */ z, size = 0.8) {
  return {
    parts: [box(size, size, size, '#8a6a42', { x, y: size / 2, z, ry: 0.2, surface: 'wood' })],
    collider: { x, z, hw: size / 2, hd: size / 2 },
  }
}
