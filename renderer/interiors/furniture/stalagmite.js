// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A stalagmite. */
export function stalagmite(/** @type {number} */ x, /** @type {number} */ z, height = 1.8) {
  return {
    parts: [part(new THREE.ConeGeometry(height * 0.22, height, 7), '#6f6a62', {
      x, y: height / 2, z, surface: 'stone', rough: 0.1,
    })],
    collider: { x, z, hw: height * 0.2, hd: height * 0.2 },
  }
}
