// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A haystack: a round stack thatched to a point, built up round a pole. */
export function haystack(/** @type {number} */ x, /** @type {number} */ z) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(1.4, 1.22, 1.25, 11), '#cdb45e', {
        x, y: 0.625, z, shade: 0.25, rough: 0.1,
      }),
      part(new THREE.ConeGeometry(1.54, 1.4, 11), '#b89f4e', {
        x, y: 1.93, z, shade: 0.25, rough: 0.08,
      }),
      part(new THREE.CylinderGeometry(0.03, 0.03, 0.6, 5), '#5a4630', { x, y: 2.85, z }),
    ],
    collider: { x, z, hw: 1.1, hd: 1.1 },
  }
}
