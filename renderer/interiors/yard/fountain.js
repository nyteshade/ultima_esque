// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * @returns {Item} A fountain: a wide basin with a spout in the middle, water standing in
 *   the bowl on top and falling from its rim in streams.
 */
export function fountain(/** @type {number} */ x, /** @type {number} */ z) {
  // Each stream leaves the bowl's rim and leans outward as it falls to the basin, with a
  // pale ring where it lands.
  const streams = [0, 1, 2, 3, 4, 5].flatMap((n) => {
    const turn = n * Math.PI / 3 + 0.3
    const out = 1.12

    return [
      part(new THREE.CylinderGeometry(0.035, 0.06, 1.75, 5), '#cfe6ee', {
        x: x + Math.sin(turn) * out,
        y: 1.55,
        z: z + Math.cos(turn) * out,
        rx: Math.cos(turn) * 0.27,
        rz: -Math.sin(turn) * 0.27,
      }),
      part(new THREE.TorusGeometry(0.16, 0.025, 4, 10), '#d8ecf2', {
        x: x + Math.sin(turn) * 1.36, y: 0.72, z: z + Math.cos(turn) * 1.36, rx: Math.PI / 2,
      }),
    ]
  })

  return {
    parts: [
      ...streams,
      part(new THREE.CylinderGeometry(0.82, 0.82, 0.04, 10), '#5aa6c4', { x, y: 2.44, z }),
      part(new THREE.CylinderGeometry(2.6, 2.8, 0.7, 16), '#bdb9ad', { x, y: 0.35, z, surface: 'stone' }),
      part(new THREE.CylinderGeometry(2.3, 2.3, 0.1, 16), '#3f8fb0', { x, y: 0.66, z }),
      part(new THREE.CylinderGeometry(0.3, 0.45, 2.2, 8), '#bdb9ad', { x, y: 1.1, z }),
      part(new THREE.CylinderGeometry(0.9, 0.3, 0.3, 10), '#bdb9ad', { x, y: 2.3, z }),
    ],
    collider: { x, z, hw: 2.7, hd: 2.7 },
  }
}
