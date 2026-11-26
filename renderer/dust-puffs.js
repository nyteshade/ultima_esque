// @ts-check

import * as THREE from 'three'
import { createDustRise, PUFF_COUNT, PUFF_OPACITY, PUFF_ROUGHNESS } from './dust-rise.js'
import { DOWNWIND } from './weather/cloud-map.js'

/**
 * Creates the dust kicked up by someone running over dry ground: a small puff at each
 * footfall that swells, drifts downwind and thins away. Wet ground raises none. When a
 * puff rises and how it grows is the rule in `dust-rise.js`; this draws them.
 *
 * @param {THREE.Scene} scene - Scene to add the puffs to.
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, z: number, terrain: string, speed: number,
 *   dry: number) => void} Call each frame with where the runner is, in meters, the
 *   terrain underfoot, their speed in meters a second (0 when not on foot) and how dry
 *   the ground is, 0–1.
 */
export function createDustPuffs(scene, groundAt, map) {
  const material = new THREE.MeshStandardMaterial({
    roughness: PUFF_ROUGHNESS,
    transparent: true,
    opacity: PUFF_OPACITY,
    depthWrite: false,
  })
  const mesh = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 8, 6), material, PUFF_COUNT)
  const rise = createDustRise(groundAt, DOWNWIND, map)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const still = new THREE.Quaternion()
  const scale = new THREE.Vector3()
  const shade = new THREE.Color()

  mesh.frustumCulled = false
  mesh.count = PUFF_COUNT
  scene.add(mesh)

  return (dt, x, z, terrain, speed, dry) => {
    const { raised, puffs } = rise(dt, x, z, terrain, speed, dry)

    puffs.forEach((puff, index) => {
      position.set(puff.x, puff.y, puff.z)
      scale.setScalar(puff.radius)
      mesh.setMatrixAt(index, matrix.compose(position, still, scale))

      // Each puff is of the dust of the ground it rose from, so one raised on a road
      // does not turn the color of the desert the runner has since reached. A puff's
      // color changes only on the frame one rises.
      if (raised && puff.color) {
        mesh.setColorAt(index, shade.set(puff.color))
      }
    })

    mesh.instanceMatrix.needsUpdate = true

    if (raised && mesh.instanceColor) {
      mesh.instanceColor.needsUpdate = true
    }
  }
}
