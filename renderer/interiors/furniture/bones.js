// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A scatter of old bones and a skull. */
export function bones(/** @type {number} */ x, /** @type {number} */ z) {
  const pale = '#d9d2bd'
  const scatter = [[0.3, 0.1, 0.4], [-0.25, 0.3, 1.9], [0.05, -0.3, 2.7], [-0.35, -0.15, 0.9]]

  return {
    parts: [
      part(new THREE.SphereGeometry(0.11, 8, 6), pale, { x, y: 0.1, z, sy: 0.9 }),
      ...scatter.map(([dx, dz, ry]) =>
        part(new THREE.CylinderGeometry(0.02, 0.02, 0.42, 5), pale, {
          x: x + dx, y: 0.03, z: z + dz, rz: Math.PI / 2, ry,
        })),
    ],
  }
}
