// @ts-check

import * as THREE from 'three'
import { STONE, box } from './common.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A stone pillar. */
export function pillar(/** @type {number} */ x, /** @type {number} */ z, height = 5, radius = 0.4) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(radius, radius, height, 12), STONE, {
        x, y: height / 2, z, surface: 'stone', repeat: 2,
      }),
      box(radius * 2.6, 0.3, radius * 2.6, STONE, { x, y: 0.15, z }),
      box(radius * 2.6, 0.3, radius * 2.6, STONE, { x, y: height - 0.15, z }),
    ],
    collider: { x, z, hw: radius * 1.3, hd: radius * 1.3 },
  }
}
