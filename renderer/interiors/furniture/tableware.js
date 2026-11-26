// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A place laid at a table: a tankard, and sometimes a wooden plate with bread on it.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {boolean} [meal] - True to set a plate beside the tankard.
 * @param {number} [y] - Height of the surface it stands on, in meters. A table top is 0.9.
 * @returns {Item} The setting. It blocks no one.
 */
export function tableware(x, z, meal = false, y = 0.9) {
  const tankard = [
    part(new THREE.CylinderGeometry(0.05, 0.055, 0.13, 8), '#7a6a52', { x, y: y + 0.065, z }),
    part(new THREE.TorusGeometry(0.035, 0.01, 4, 8, Math.PI), '#7a6a52', {
      x: x + 0.055, y: y + 0.065, z, rz: -Math.PI / 2,
    }),
  ]
  const plate = meal
    ? [
      part(new THREE.CylinderGeometry(0.13, 0.11, 0.02, 10), '#8a6a42', {
        x: x - 0.26, y: y + 0.01, z: z + 0.02,
      }),
      part(new THREE.SphereGeometry(0.07, 8, 6), '#c9a56a', {
        x: x - 0.26, y: y + 0.05, z: z + 0.02, sy: 0.6, sz: 1.3,
      }),
    ]
    : []

  return { parts: [...tankard, ...plate] }
}
