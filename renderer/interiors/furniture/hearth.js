// @ts-check

import * as THREE from 'three'
import { STONE, box } from './common.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A hearth against the back wall, with a fire in it. */
export function hearth(/** @type {number} */ x, /** @type {number} */ z, w = 2.6) {
  return {
    parts: [
      box(w, 2.4, 0.9, STONE, { x, y: 1.2, z, surface: 'stone' }),
      box(w * 0.6, 1.1, 0.5, '#15120f', { x, y: 0.65, z: z + 0.25 }),
      part(new THREE.ConeGeometry(0.35, 0.8, 6), '#ff9a3a', { x, y: 0.55, z: z + 0.35 }),
      box(w * 0.45, 2.6, 0.7, STONE, { x, y: 3.6, z, surface: 'stone' }),
    ],
    collider: { x, z, hw: w / 2, hd: 0.6 },
    light: { x, y: 1.2, z: z + 1.2, color: '#ff9a4a', power: 13 },
  }
}
