// @ts-check

import * as THREE from 'three'
import { createFoliageBuilder, crownCore, leafCrown } from '../foliage.js'
import { model, part } from '../paint.js'

/**
 * A shrub: a few low mounds of leaf clusters, each on a short stem and filled inside so
 * it can't be seen through.
 *
 * @param {{ x: number, z: number, r: number, color: string }[]} blobs - Mound offsets and
 *   radius, in meters.
 * @returns {{ geometry: THREE.BufferGeometry, foliage: THREE.BufferGeometry }} The stems
 *   and the leaves.
 */
export function shrub(blobs) {
  const builder = createFoliageBuilder()

  blobs.forEach((blob, index) => {
    leafCrown(builder, {
      ...blob,
      y: blob.r * 0.6,
      flat: 0.75,
      cards: 14,
      seed: index + 31,
    })
    crownCore(builder, {
      x: blob.x, y: blob.r * 0.5, z: blob.z, r: blob.r * 0.55, flat: 0.75, detail: 0,
    })
  })

  return {
    geometry: model(blobs.map((blob) =>
      part(new THREE.CylinderGeometry(0.03, 0.06, blob.r * 0.7, 4), '#4a3a28', {
        x: blob.x,
        y: blob.r * 0.35,
        z: blob.z,
      }))),
    foliage: builder.geometry(),
  }
}
