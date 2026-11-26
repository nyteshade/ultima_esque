// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A cat asleep on the floor, curled up with its tail round it.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {string} [fur] - Color of its coat.
 * @returns {Item} The cat. It is small enough to step over.
 */
export function cat(x, z, fur = '#3a3430') {
  return {
    parts: [
      part(new THREE.SphereGeometry(0.17, 10, 8), fur, { x, y: 0.1, z, sy: 0.6, sz: 1.25 }),
      part(new THREE.SphereGeometry(0.085, 8, 6), fur, { x: x + 0.1, y: 0.11, z: z + 0.17 }),
      part(new THREE.ConeGeometry(0.03, 0.06, 4), fur, { x: x + 0.14, y: 0.2, z: z + 0.14 }),
      part(new THREE.ConeGeometry(0.03, 0.06, 4), fur, { x: x + 0.06, y: 0.2, z: z + 0.2 }),
      part(new THREE.TorusGeometry(0.17, 0.025, 5, 10, Math.PI), fur, {
        x: x - 0.02, y: 0.04, z: z - 0.02, rx: Math.PI / 2, ry: 0.6,
      }),
    ],
  }
}
