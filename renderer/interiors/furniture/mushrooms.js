// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A cluster of softly glowing mushrooms. */
export function mushrooms(/** @type {number} */ x, /** @type {number} */ z, glow = '#8dffd0') {
  const caps = [[0, 0, 0.3], [0.3, 0.15, 0.2], [-0.2, 0.25, 0.16]]

  return {
    parts: caps.flatMap(([dx, dz, r]) => [
      part(new THREE.CylinderGeometry(r * 0.2, r * 0.25, r * 1.6, 6), '#d8d2c0', {
        x: x + dx, y: r * 0.8, z: z + dz,
      }),
      part(new THREE.ConeGeometry(r, r * 0.7, 8), glow, { x: x + dx, y: r * 1.9, z: z + dz }),
    ]),
    light: { x, y: 0.9, z, color: glow, power: 3.5 },
  }
}
