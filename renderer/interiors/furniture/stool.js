// @ts-check

import * as THREE from 'three'
import { DARK_WOOD, WOOD } from './common.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A three-legged stool. */
export function stool(/** @type {number} */ x, /** @type {number} */ z) {
  const legs = [0, 2.1, 4.2].map((turn) =>
    part(new THREE.CylinderGeometry(0.025, 0.03, 0.42, 5), DARK_WOOD, {
      x: x + Math.cos(turn) * 0.12, y: 0.21, z: z + Math.sin(turn) * 0.12,
    }))

  return {
    parts: [
      part(new THREE.CylinderGeometry(0.19, 0.19, 0.05, 10), WOOD, { x, y: 0.44, z, surface: 'wood' }),
      ...legs,
    ],
    collider: { x, z, hw: 0.18, hd: 0.18 },
  }
}
