// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A boulder. */
export function boulder(/** @type {number} */ x, /** @type {number} */ z, radius = 1.2) {
  return {
    parts: [part(new THREE.IcosahedronGeometry(radius, 1), '#67625b', {
      x, y: radius * 0.45, z, sy: 0.8, rough: 0.25, surface: 'stone', shade: 0.3,
    })],
    collider: { x, z, hw: radius * 0.85, hd: radius * 0.85 },
  }
}
