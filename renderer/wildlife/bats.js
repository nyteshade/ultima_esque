// @ts-check

import * as THREE from 'three'
import { BAT_COLOR, BAT_COUNT, createBatColony } from './bat-colony.js'

/**
 * Creates the bats that come out at dusk: small dark shapes that flit and jink a few
 * meters overhead, hunting the insects that rise in the evening air. Where each bat is
 * comes from the rule in `bat-colony.js`; this draws them.
 *
 * @param {THREE.Scene} scene - Scene to add the bats to.
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {(dt: number, x: number, y: number, z: number, out: number) => void} Call each
 *   frame with the frame time, a point in meters to hunt round (the avatar's head) and
 *   how much the bats are out, 0–1: nothing by day, everything in the dark.
 */
export function createBats(scene, map) {
  const skin = new THREE.MeshBasicMaterial({ color: BAT_COLOR, side: THREE.DoubleSide })
  const wing = new THREE.BufferGeometry()

  // One wing: a ragged triangle from the body out to the tip.
  wing.setAttribute('position', new THREE.Float32BufferAttribute([
    0, 0, 0.06, 0.2, 0, 0.02, 0.1, 0, -0.07,
    0, 0, 0.06, 0.1, 0, -0.07, 0, 0, -0.05,
  ], 3))

  const colony = createBatColony(map)
  const bats = Array.from({ length: BAT_COUNT }, () => {
    const group = new THREE.Group()
    const wings = [-1, 1].map((side) => {
      const mesh = new THREE.Mesh(wing, skin)

      mesh.scale.x = side
      group.add(mesh)

      return mesh
    })

    group.visible = false
    scene.add(group)

    return { group, wings }
  })

  return (dt, x, y, z, out) => {
    colony(dt, x, y, z, out).forEach((bat, index) => {
      const { group, wings } = bats[index]

      group.visible = bat.visible
      group.rotation.y = bat.heading
      group.position.set(bat.x, bat.y, bat.z)
      wings[0].rotation.z = bat.wing
      wings[1].rotation.z = -bat.wing
    })
  }
}
