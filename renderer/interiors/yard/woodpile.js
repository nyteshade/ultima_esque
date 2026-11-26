// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A stack of split firewood, three rows high, with a chopping block and an axe beside it.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @returns {Item} The woodpile.
 */
export function woodpile(x, z) {
  const logs = []

  for (let row = 0; row < 3; row++) {
    for (let i = 0; i < 6 - row; i++) {
      logs.push(part(new THREE.CylinderGeometry(0.13, 0.13, 0.9, 6), row % 2 === 0 ? '#8a6a42' : '#7a5c3c', {
        x: x - 0.7 + i * 0.28 + row * 0.14, y: 0.14 + row * 0.24, z, rx: Math.PI / 2, surface: 'bark',
      }))
    }
  }

  return {
    parts: [
      ...logs,
      part(new THREE.CylinderGeometry(0.26, 0.28, 0.45, 9), '#6b4a2e', {
        x: x + 1.5, y: 0.225, z: z + 0.2, surface: 'bark',
      }),
      part(new THREE.BoxGeometry(0.04, 0.7, 0.04), '#7a5c3c', { x: x + 1.5, y: 0.75, z: z + 0.2, rz: 0.5 }),
      part(new THREE.BoxGeometry(0.2, 0.14, 0.03), '#9aa0a8', { x: x + 1.34, y: 0.55, z: z + 0.2, rz: 0.5 }),
    ],
    collider: { x, z, hw: 0.95, hd: 0.5 },
  }
}
