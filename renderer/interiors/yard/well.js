// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A stone well with a little roof. */
export function well(/** @type {number} */ x, /** @type {number} */ z) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(1.1, 1.2, 0.9, 12), '#9a958b', { x, y: 0.45, z, surface: 'stone' }),
      part(new THREE.CylinderGeometry(0.85, 0.85, 0.1, 12), '#1d3a4a', { x, y: 0.8, z }),
      part(new THREE.BoxGeometry(0.14, 2.2, 0.14), '#4f3a26', { x: x - 1.0, y: 1.6, z }),
      part(new THREE.BoxGeometry(0.14, 2.2, 0.14), '#4f3a26', { x: x + 1.0, y: 1.6, z }),
      part(new THREE.ConeGeometry(1.6, 0.9, 4), '#7a3a2c', { x, y: 3.1, z, ry: Math.PI / 4 }),
    ],
    collider: { x, z, hw: 1.2, hd: 1.2 },
  }
}
