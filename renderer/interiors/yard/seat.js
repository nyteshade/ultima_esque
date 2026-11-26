// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A stone garden seat.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {boolean} [turned] - True to set it running north to south.
 * @returns {Item} The seat.
 */
export function seat(x, z, turned = false) {
  const w = turned ? 0.6 : 2
  const d = turned ? 2 : 0.6

  return {
    parts: [
      part(new THREE.BoxGeometry(w, 0.14, d), '#b3aea2', { x, y: 0.5, z, surface: 'stone' }),
      part(new THREE.BoxGeometry(turned ? 0.5 : 0.3, 0.44, turned ? 0.3 : 0.5), '#9a958b', {
        x: x - (turned ? 0 : 0.7), y: 0.22, z: z - (turned ? 0.7 : 0),
      }),
      part(new THREE.BoxGeometry(turned ? 0.5 : 0.3, 0.44, turned ? 0.3 : 0.5), '#9a958b', {
        x: x + (turned ? 0 : 0.7), y: 0.22, z: z + (turned ? 0.7 : 0),
      }),
    ],
    collider: { x, z, hw: w / 2, hd: d / 2 },
  }
}
