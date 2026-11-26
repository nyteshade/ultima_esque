// @ts-check

import * as THREE from 'three'
import { onWall } from '../window.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A torch in an iron bracket on a wall: a short stick angled out from the wall with a
 * small flame at its tip.
 *
 * @param {number} x - Where the bracket meets the wall, in meters.
 * @param {number} z - Where the bracket meets the wall, in meters.
 * @param {number} turn - Which way the wall faces, from `FACING` in `../window.js`.
 * @param {boolean} [lit] - False for a torch that is drawn but casts no light. Rooms have
 *   more torches than a scene can afford lights for.
 * @returns {Item} The torch. It hangs above head height and blocks no one.
 */
export function sconce(x, z, turn, lit = true) {
  const at = onWall(x, 2.05, z, turn)
  const tipX = x + Math.sin(turn) * 0.32
  const tipZ = z + Math.cos(turn) * 0.32

  return {
    parts: [
      at(0.12, 0.3, 0.04, '#2f2d2b', 0, 0, 0.02),
      at(0.05, 0.05, 0.22, '#2f2d2b', 0, -0.08, 0.13),
      at(0.05, 0.42, 0.05, '#5a4330', 0, 0.1, 0.27, { rx: 0.35, surface: 'wood' }),
      part(new THREE.ConeGeometry(0.06, 0.2, 6), '#ffb04a', { x: tipX, y: 2.46, z: tipZ }),
      part(new THREE.ConeGeometry(0.035, 0.12, 5), '#fff0b0', { x: tipX, y: 2.44, z: tipZ }),
    ],
    light: lit ? { x: tipX, y: 2.5, z: tipZ, color: '#ffb066', power: 5 } : undefined,
  }
}
