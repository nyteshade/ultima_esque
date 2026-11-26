// @ts-check

import * as THREE from 'three'
import {
  createBreathPuffs, PUFF_COLOR, PUFF_COUNT, PUFF_OPACITY, PUFF_ROUGHNESS,
} from './breath-puffs.js'

/**
 * Creates the breath that shows in cold air: a small white puff in front of the face at
 * every breath out, which swells, rises a little and is gone. Running makes the breaths
 * come faster. Where each puff is comes from the rule in `breath-puffs.js`; this draws
 * them.
 *
 * @param {THREE.Scene} scene - Scene to add the puffs to.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, turn: number, cold: boolean,
 *   effort: number) => void} Call each frame with where the head is, in meters, which
 *   way the body faces, in radians, whether the air is cold enough to show breath, and
 *   how hard the avatar is working, 0–1.
 */
export function createBreath(scene, map) {
  const material = new THREE.MeshStandardMaterial({
    color: PUFF_COLOR,
    roughness: PUFF_ROUGHNESS,
    transparent: true,
    opacity: PUFF_OPACITY,
    depthWrite: false,
  })
  const mesh = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 8, 6), material, PUFF_COUNT)
  const puffs = createBreathPuffs(map)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()

  mesh.frustumCulled = false
  mesh.renderOrder = 3
  scene.add(mesh)

  return (dt, x, y, z, turn, cold, effort) => {
    puffs(dt, x, y, z, turn, cold, effort).forEach((puff, index) => {
      position.set(puff.x, puff.y, puff.z)
      scale.setScalar(puff.radius)
      mesh.setMatrixAt(index, matrix.compose(position, still, scale))
    })

    mesh.instanceMatrix.needsUpdate = true
  }
}
