// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A lit candle on a holder. It stands on whatever is at the height given.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {number} [y] - Height of the surface it stands on, in meters. A table top is 0.9.
 * @returns {Item} The candle. It blocks no one.
 */
export function candle(x, z, y = 0.9) {
  return {
    parts: [
      part(new THREE.CylinderGeometry(0.07, 0.08, 0.02, 8), '#8a7a4a', { x, y: y + 0.01, z }),
      part(new THREE.CylinderGeometry(0.022, 0.025, 0.16, 6), '#efe6cf', { x, y: y + 0.1, z }),
    ],
    light: { x, y: y + 0.27, z, color: '#ffc27a', power: 1.6 },
  }
}
