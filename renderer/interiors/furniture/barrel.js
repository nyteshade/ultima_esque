// @ts-check

import * as THREE from 'three'
import { WOOD } from './common.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** @returns {Item} A barrel. */
export function barrel(/** @type {number} */ x, /** @type {number} */ z) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(0.42, 0.38, 1.0, 12), WOOD, { x, y: 0.5, z, surface: 'wood' }),
      part(new THREE.TorusGeometry(0.42, 0.03, 5, 14), '#3c3a38', { x, y: 0.75, z, rx: Math.PI / 2 }),
      part(new THREE.TorusGeometry(0.41, 0.03, 5, 14), '#3c3a38', { x, y: 0.25, z, rx: Math.PI / 2 }),
    ],
    collider: { x, z, hw: 0.42, hd: 0.42 },
  }
}
