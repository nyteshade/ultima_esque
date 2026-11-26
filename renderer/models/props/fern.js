// @ts-check

import * as THREE from 'three'
import { bough, createFoliageBuilder } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * A fern: fronds arching up and out from one crown at ground level.
 *
 * @param {number} reach - Frond length, in meters.
 * @param {number} fronds - How many fronds.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} A small
 *   root crown and the fronds.
 */
export function fern(reach, fronds) {
  const builder = createFoliageBuilder()

  for (let frond = 0; frond < fronds; frond++) {
    const turn = frond / fronds * Math.PI * 2
    const lift = frond % 2 === 0 ? 0.55 : 0.25

    bough(
      builder,
      new THREE.Vector3(0, 0.08, 0),
      new THREE.Vector3(
        Math.cos(turn) * reach * Math.cos(lift),
        reach * Math.sin(lift),
        Math.sin(turn) * reach * Math.cos(lift),
      ),
      reach * 0.5,
      new THREE.Color(frond % 2 === 0 ? '#4f9038' : '#3f7a2e'),
    )
  }

  return {
    geometry: model([part(new THREE.IcosahedronGeometry(0.12, 0), '#3a2c1c', { y: 0.06 })]),
    foliage: builder.geometry(),
  }
}
