// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A run of fence along x. */
export function fence(/** @type {number} */ x, /** @type {number} */ z, length = 8) {
  const posts = Array.from({ length: Math.floor(length / 2) + 1 }, (_, i) =>
    part(new THREE.BoxGeometry(0.14, 1.1, 0.14), '#5d4630', { x: x - length / 2 + i * 2, y: 0.55, z }))

  return {
    parts: [
      ...[0.9, 0.5].map((y) => part(new THREE.BoxGeometry(length, 0.1, 0.08), '#6f5436', {
        x, y, z, surface: 'wood', swap: true, repeat: length / 2,
      })),
      ...posts,
    ],
    collider: { x, z, hw: length / 2, hd: 0.15 },
  }
}
