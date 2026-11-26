// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A street lamp: a lantern on a post. Its glass glows after dark and it lights the ground
 * around it.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @returns {Item} The lamp.
 */
export function lamp(x, z) {
  const glass = part(new THREE.BoxGeometry(0.3, 0.4, 0.3), '#ffffff', { x, y: 3.1, z })

  glass.userData.glass = 'lit'

  return {
    parts: [
      part(new THREE.CylinderGeometry(0.06, 0.09, 2.9, 6), '#2f2d2b', { x, y: 1.45, z }),
      part(new THREE.BoxGeometry(0.42, 0.06, 0.42), '#2f2d2b', { x, y: 2.88, z }),
      part(new THREE.ConeGeometry(0.32, 0.25, 4), '#2f2d2b', { x, y: 3.42, z, ry: Math.PI / 4 }),
      glass,
    ],
    collider: { x, z, hw: 0.12, hd: 0.12 },
    lamp: { x, y: 3.1, z },
  }
}
