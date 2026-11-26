// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A weathered stone figure on a plinth: someone the place remembers.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @returns {Item} The statue.
 */
export function statue(x, z) {
  const stone = '#b9b5aa'

  return {
    parts: [
      part(new THREE.BoxGeometry(1.6, 0.3, 1.6), '#9a958b', { x, y: 0.15, z, surface: 'stone' }),
      part(new THREE.BoxGeometry(1.1, 1.2, 1.1), stone, { x, y: 0.9, z, surface: 'masonry' }),
      part(new THREE.CylinderGeometry(0.2, 0.34, 1.5, 8), stone, { x, y: 2.25, z }),
      part(new THREE.CylinderGeometry(0.36, 0.22, 0.75, 8), stone, { x, y: 3.1, z }),
      part(new THREE.SphereGeometry(0.2, 10, 8), stone, { x, y: 3.72, z }),
      part(new THREE.BoxGeometry(0.12, 0.8, 0.12), stone, { x: x - 0.4, y: 3.0, z, rz: -0.25 }),
      part(new THREE.BoxGeometry(0.12, 1.1, 0.12), stone, { x: x + 0.46, y: 3.4, z, rz: 0.9 }),
    ],
    collider: { x, z, hw: 0.8, hd: 0.8, h: 4 },
  }
}
