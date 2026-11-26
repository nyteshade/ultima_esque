// @ts-check

import * as THREE from 'three'
import { createFoliageBuilder, crownCore, leafCrown } from '../../models/foliage.js'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A tree: a trunk and limbs under a crown of leaf clusters.
 *
 * @param {number} x - Position, in meters.
 * @param {number} z - Position, in meters.
 * @param {number} [height] - Height, in meters.
 * @param {number} [vary] - Any number, 0–1, to make this tree differ from the next.
 * @returns {Item} The tree.
 */
export function tree(x, z, height = 6, vary = 0.5) {
  const builder = createFoliageBuilder()
  const greens = ['#5a9a42', '#63a049', '#4f8a3c', '#6aa74c']
  const reach = height * 0.36

  leafCrown(builder, {
    x,
    y: height * 0.68,
    z,
    r: reach,
    color: greens[Math.floor(vary * greens.length) % greens.length],
    seed: 1 + Math.floor(vary * 997),
  })

  crownCore(builder, { x, y: height * 0.68, z, r: reach * 0.52 })

  return {
    parts: [
      part(new THREE.CylinderGeometry(0.16, 0.3, height * 0.55, 7), '#5f4630', {
        x, y: height * 0.275, z, surface: 'bark', repeat: height / 4,
      }),
    ],
    foliage: builder.geometry(),
    collider: { x, z, hw: 0.35, hd: 0.35 },
  }
}
