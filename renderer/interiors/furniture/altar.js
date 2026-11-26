// @ts-check

import * as THREE from 'three'
import { box } from './common.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A stone altar with a glowing crystal floating over it. */
export function altar(/** @type {number} */ x, /** @type {number} */ z, glow = '#7fe9ff') {
  return {
    parts: [
      box(1.8, 1.0, 1.0, '#d9d6cc', { x, y: 0.5, z, surface: 'stone' }),
      part(new THREE.OctahedronGeometry(0.34, 0), glow, { x, y: 1.7, z, sy: 1.5 }),
    ],
    collider: { x, z, hw: 0.9, hd: 0.5 },
    light: { x, y: 1.9, z, color: glow, power: 10 },
  }
}
