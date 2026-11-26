// @ts-check

import * as THREE from 'three'
import {
  createFootprintTrail, PRINT_ACROSS, PRINT_ALONG, PRINT_COLOR, PRINT_DISC, PRINT_DISC_SIDES,
  PRINT_LIFT, PRINT_OPACITY, PRINTS,
} from './footprint-trail.js'

/**
 * Leaves the avatar's footprints in snow and sand: a trail of left and right prints
 * that follows it, with the oldest fading out of the far end. When a print is left and
 * where is the rule in `footprint-trail.js`; this draws them.
 *
 * @param {THREE.Scene} scene - Scene to add the prints to.
 * @param {(x: number, z: number) => number} groundAt - Ground height at a point, all in
 *   meters.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(x: number, z: number, terrain: string, walking: boolean) => void} Call each
 *   frame with the avatar's position in meters, the terrain underfoot and whether the
 *   avatar is on foot.
 */
export function createFootprints(scene, groundAt, map) {
  const shape = new THREE.CircleGeometry(PRINT_DISC, PRINT_DISC_SIDES)

  shape.rotateX(-Math.PI / 2)

  const mesh = new THREE.InstancedMesh(
    shape,
    new THREE.MeshBasicMaterial({
      color: PRINT_COLOR,
      transparent: true,
      opacity: PRINT_OPACITY,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -2,
    }),
    PRINTS,
  )
  const trail = createFootprintTrail(map)
  const matrix = new THREE.Matrix4()
  const position = new THREE.Vector3()
  const turn = new THREE.Quaternion()
  const size = new THREE.Vector3(PRINT_ACROSS, 1, PRINT_ALONG)
  const up = new THREE.Vector3(0, 1, 0)

  mesh.count = 0
  mesh.frustumCulled = false
  // After the water, so prints left on sea ice are not painted over by it.
  mesh.renderOrder = 2
  scene.add(mesh)

  return (x, z, terrain, walking) => {
    const print = trail(x, z, terrain, walking)

    if (!print) {
      return
    }

    position.set(print.x, groundAt(print.x, print.z) + PRINT_LIFT, print.z)
    turn.setFromAxisAngle(up, print.turn)
    mesh.setMatrixAt(print.slot, matrix.compose(position, turn, size))
    mesh.instanceMatrix.needsUpdate = true
    mesh.count = print.count
  }
}
