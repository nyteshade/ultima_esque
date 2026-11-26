// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A brazier: a small bowl of coals on an iron stand. */
export function brazier(/** @type {number} */ x, /** @type {number} */ z) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(0.04, 0.14, 0.8, 6), '#2f2d2b', { x, y: 0.4, z }),
      part(new THREE.CylinderGeometry(0.26, 0.12, 0.2, 10), '#2f2d2b', { x, y: 0.88, z }),
      part(new THREE.ConeGeometry(0.13, 0.3, 6), '#ffb04a', { x, y: 1.12, z }),
    ],
    collider: { x, z, hw: 0.26, hd: 0.26 },
    light: { x, y: 1.4, z, color: '#ffb066', power: 6 },
  }
}
