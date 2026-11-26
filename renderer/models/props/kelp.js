// @ts-check

import * as THREE from 'three'
import { bough, createFoliageBuilder } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * Kelp: tall fronds rising from a holdfast on the seabed.
 *
 * @param {number} height - Height of the tallest frond, in meters.
 * @param {number} fronds - How many fronds.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} The
 *   holdfast and the fronds.
 */
export function kelp(height, fronds) {
  const builder = createFoliageBuilder()

  for (let frond = 0; frond < fronds; frond++) {
    const turn = frond / fronds * Math.PI * 2
    const tall = height * (0.6 + 0.4 * ((frond * 5) % 7) / 6)

    bough(
      builder,
      new THREE.Vector3(Math.cos(turn) * 0.15, 0.05, Math.sin(turn) * 0.15),
      new THREE.Vector3(Math.cos(turn) * tall * 0.18, tall, Math.sin(turn) * tall * 0.18),
      0.9,
      new THREE.Color(frond % 2 === 0 ? '#6f8a3a' : '#59752f'),
    )
  }

  return {
    geometry: model([part(new THREE.IcosahedronGeometry(0.3, 0), '#4a4a36', { y: 0.1, sy: 0.5 })]),
    foliage: builder.geometry(),
  }
}
