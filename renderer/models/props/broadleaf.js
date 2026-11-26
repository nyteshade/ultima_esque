// @ts-check

import * as THREE from 'three'
import { createFoliageBuilder, crownCore, leafCrown } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * A broadleaf tree: a trunk under one or more crowns of leaf clusters. Each crown has a
 * dark core inside it, so you can't see daylight straight through the tree.
 *
 * @param {number} height - Total height, in meters.
 * @param {{ x: number, z: number, r: number, color: string, flat?: number }[]} crowns -
 *   Crowns. Offsets and radius are in meters; `flat` squashes a crown toward a parasol.
 * @param {{ trunk?: number, bark?: string }} [look] - Trunk height as a share of the
 *   tree, and bark color.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} The trunk
 *   and the leaves.
 */
export function broadleaf(height, crowns, look = {}) {
  const trunk = height * (look.trunk ?? 0.5)
  const builder = createFoliageBuilder()
  crowns.forEach((crown, index) => {
    const flat = crown.flat ?? 0.85
    const y = height - crown.r * flat * 0.9

    leafCrown(builder, { ...crown, y, flat, seed: index + 1 + Math.round(height * 10) })
    crownCore(builder, { x: crown.x, y, z: crown.z, r: crown.r * 0.55, flat })
  })
  const limbs = crowns.map((crown) => part(
    new THREE.CylinderGeometry(0.08, 0.16, Math.hypot(crown.x, crown.z, height - trunk) || 1, 5),
    look.bark ?? '#6b5846',
    {
      x: crown.x / 2,
      y: (height + trunk) / 2 - crown.r * 0.5,
      z: crown.z / 2,
      rz: -Math.atan2(crown.x, height - trunk),
      rx: Math.atan2(crown.z, height - trunk),
      surface: 'bark',
    },
  ))

  return {
    geometry: model([
      part(new THREE.CylinderGeometry(0.2, 0.34, trunk, 7), look.bark ?? '#6b5846', {
        y: trunk / 2,
        surface: 'bark',
        repeat: trunk / 2,
      }),
      ...limbs,
    ]),
    foliage: builder.geometry(),
  }
}
