// @ts-check

import * as THREE from 'three'
import {
  BUBBLE_COLOR, BUBBLE_COUNT, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, createBubbleStream,
} from './bubble-stream.js'

/** Faces round a bubble, and rings of faces from its top to its bottom. */
const FACES_ROUND = 8
const RINGS_DOWN = 6

/**
 * Creates the bubbles a diver breathes out: each leaves the diver's head, wobbles its
 * way up, swelling as it rises, and is gone when it reaches the surface. Where each
 * bubble is comes from the rule in `bubble-stream.js`; this draws them.
 *
 * @param {THREE.Scene} scene - Scene to add the bubbles to.
 * @param {number} surface - Height of mean sea level, in meters.
 * @param {import('./sea.js').Sea} sea - The sea at this moment, for where its surface
 *   stands over each bubble.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, diving: boolean) => void} Call
 *   each frame with the position of the diver's head, in meters, and whether it is under
 *   the water.
 */
export function createBubbles(scene, surface, sea, map) {
  const mesh = new THREE.InstancedMesh(
    new THREE.SphereGeometry(1, FACES_ROUND, RINGS_DOWN),
    new THREE.MeshStandardMaterial({
      color: BUBBLE_COLOR,
      roughness: BUBBLE_ROUGHNESS,
      transparent: true,
      opacity: BUBBLE_OPACITY,
      depthWrite: false,
    }),
    BUBBLE_COUNT,
  )
  const stream = createBubbleStream(surface, sea.riseAt, Math.random, map)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()

  mesh.frustumCulled = false
  scene.add(mesh)

  return (dt, x, y, z, diving) => {
    stream(dt, x, y, z, diving).forEach((bubble, index) => {
      position.set(bubble.x, bubble.y, bubble.z)
      scale.setScalar(bubble.radius)
      mesh.setMatrixAt(index, matrix.compose(position, still, scale))
    })

    mesh.instanceMatrix.needsUpdate = true
  }
}
