// @ts-check

import * as THREE from 'three'
import { foliageWind } from '../models/foliage.js'
import { DOWNWIND } from '../weather/cloud-map.js'
import { puffAt, PUFFS, smokeOpacity, THICK } from './smoke-puffs.js'

/**
 * Creates chimney smoke: puffs that leave each chimney in turn, rise, lean over as far
 * as the wind is blowing, swell and thin away.
 *
 * @param {{ x: number, y: number, z: number }[]} chimneys - Tops of the chimneys.
 * @returns {{ mesh: THREE.InstancedMesh,
 *   update: (seconds: number, fires?: number) => void }} The smoke. `fires` is how well
 *   the fires below are burning, 0–1: banked for the night they give only a wisp.
 */
export function createSmoke(chimneys) {
  const material = new THREE.MeshStandardMaterial({
    color: '#b9b6b2',
    roughness: 1,
    transparent: true,
    opacity: THICK,
    depthWrite: false,
  })
  const mesh = new THREE.InstancedMesh(
    new THREE.SphereGeometry(0.5, 12, 9),
    material,
    Math.max(1, chimneys.length * PUFFS),
  )
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()

  mesh.frustumCulled = false
  mesh.count = chimneys.length * PUFFS

  return {
    mesh,
    update: (seconds, fires = 1) => {
      material.opacity = smokeOpacity(fires)

      chimneys.forEach((chimney, c) => {
        for (let puff = 0; puff < PUFFS; puff++) {
          // The same wind that moves the leaves.
          const at = puffAt(chimney, c, puff, seconds, foliageWind.value, DOWNWIND)

          position.set(at.x, at.y, at.z)
          scale.setScalar(at.size)
          mesh.setMatrixAt(c * PUFFS + puff, matrix.compose(position, still, scale))
        }
      })
      mesh.instanceMatrix.needsUpdate = true
    },
  }
}
