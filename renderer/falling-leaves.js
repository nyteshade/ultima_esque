// @ts-check

import * as THREE from 'three'
import {
  createLeafFall, LEAF_COUNT, LEAF_ROUGHNESS, LEAF_SHADES, LEAF_SIZE,
} from './leaf-fall.js'
import { DOWNWIND } from './weather/cloud-map.js'

/**
 * Creates the leaves that come down in woodland: one here and there in still air, a
 * steady fall when the wind gets up. Each turns and sideslips as it drops, drifts
 * downwind and lies where it lands for a moment before another takes its place. When one
 * falls and how it moves is the rule in `leaf-fall.js`; this draws them.
 *
 * @param {THREE.Scene} scene - Scene to add the leaves to.
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, z: number, terrain: string, wind: number) => void}
 *   Call each frame with where the avatar is, in meters, the terrain underfoot and how
 *   hard the wind is blowing, 0–1.
 */
export function createFallingLeaves(scene, groundAt, map) {
  const material = new THREE.MeshStandardMaterial({
    roughness: LEAF_ROUGHNESS,
    side: THREE.DoubleSide,
  })
  const mesh = new THREE.InstancedMesh(new THREE.PlaneGeometry(...LEAF_SIZE), material, LEAF_COUNT)
  const fall = createLeafFall(groundAt, DOWNWIND, map)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const turn = new THREE.Quaternion()
  const tumble = new THREE.Euler()
  const size = new THREE.Vector3(1, 1, 1)
  const shade = new THREE.Color()

  for (let index = 0; index < LEAF_COUNT; index++) {
    mesh.setColorAt(index, shade.set(LEAF_SHADES[index % LEAF_SHADES.length]))
  }

  mesh.frustumCulled = false
  scene.add(mesh)

  return (dt, x, z, terrain, wind) => {
    fall(dt, x, z, terrain, wind).forEach((leaf, index) => {
      position.set(leaf.x, leaf.y, leaf.z)
      turn.setFromEuler(tumble.set(leaf.pitch, leaf.yaw, leaf.roll))
      mesh.setMatrixAt(index, matrix.compose(position, turn, size))
    })

    mesh.instanceMatrix.needsUpdate = true
  }
}
