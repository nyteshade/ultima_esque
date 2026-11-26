// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A two-wheeled cart with a load of sacks, resting on its shafts.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {number} [turn] - Which way it points, in radians.
 * @returns {Item} The cart.
 */
export function cart(x, z, turn = 0) {
  const cos = Math.cos(turn)
  const sin = Math.sin(turn)
  /**
   * @param {THREE.BufferGeometry} shape - Shape.
   * @param {string} color - Color.
   * @param {number} lx - Offset across the cart.
   * @param {number} y - Height.
   * @param {number} lz - Offset along the cart.
   * @param {import('../../models/paint.js').Placement} [look] - Other placement.
   * @returns {THREE.BufferGeometry} One part of the cart.
   */
  const at = (shape, color, lx, y, lz, look = {}) => part(shape, color, {
    ...look,
    x: x + lx * cos + lz * sin,
    y,
    z: z - lx * sin + lz * cos,
    ry: turn + (look.ry ?? 0),
  })
  const wheel = (/** @type {number} */ side) => at(
    new THREE.CylinderGeometry(0.55, 0.55, 0.1, 14),
    '#4f3a26',
    side * 0.95,
    0.55,
    0,
    { rz: Math.PI / 2, surface: 'wood' },
  )

  return {
    parts: [
      at(new THREE.BoxGeometry(1.7, 0.12, 2.6), '#7a5c3c', 0, 0.75, 0, { surface: 'wood', swap: true }),
      at(new THREE.BoxGeometry(0.08, 0.5, 2.6), '#6a4e32', -0.85, 1.05, 0, { surface: 'wood', swap: true }),
      at(new THREE.BoxGeometry(0.08, 0.5, 2.6), '#6a4e32', 0.85, 1.05, 0, { surface: 'wood', swap: true }),
      at(new THREE.BoxGeometry(1.7, 0.5, 0.08), '#6a4e32', 0, 1.05, -1.3, { surface: 'wood', swap: true }),
      wheel(-1),
      wheel(1),
      at(new THREE.BoxGeometry(0.08, 0.08, 2.0), '#4f3a26', -0.6, 0.55, 2.1, { rx: 0.22 }),
      at(new THREE.BoxGeometry(0.08, 0.08, 2.0), '#4f3a26', 0.6, 0.55, 2.1, { rx: 0.22 }),
      at(new THREE.SphereGeometry(0.34, 8, 6), '#c9b48a', -0.3, 1.05, -0.5, { sy: 0.7 }),
      at(new THREE.SphereGeometry(0.34, 8, 6), '#bfa97e', 0.35, 1.05, 0.2, { sy: 0.7 }),
      at(new THREE.SphereGeometry(0.3, 8, 6), '#c9b48a', -0.1, 1.38, -0.1, { sy: 0.7 }),
    ],
    collider: { x, z, hw: 1.3, hd: 1.5 },
  }
}
