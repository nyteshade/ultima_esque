// @ts-check

import * as THREE from 'three'
import { createFishSchool, FISH_COLORS } from './fish-school.js'

/**
 * Creates a school of fish that swims around the camera while it is under the sea.
 *
 * Each fish is a slim body with a tail that wags. Where each fish is comes from the rule
 * in `fish-school.js`; this draws them.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {{ group: THREE.Group, update: (dt: number, camera: THREE.Camera,
 *   underwater: boolean, floorAt: (x: number, z: number) => number) => void }} The
 *   school. `floorAt` gives the height of the seabed in meters, so fish stay above it.
 */
export function createFish(map) {
  const group = new THREE.Group()
  const body = new THREE.SphereGeometry(0.12, 8, 6)
  const tail = new THREE.ConeGeometry(0.09, 0.16, 4)

  body.scale(0.45, 0.8, 1.9)
  tail.rotateX(-Math.PI / 2)
  tail.scale(0.3, 1, 1)

  const rule = createFishSchool(map)
  const school = rule.sizes.map((size, index) => {
    const material = new THREE.MeshStandardMaterial({
      color: FISH_COLORS[index % FISH_COLORS.length],
      roughness: 0.35,
      metalness: 0.3,
    })
    const fish = new THREE.Group()
    const fin = new THREE.Mesh(tail, material)

    fin.position.z = -0.28
    fish.add(new THREE.Mesh(body, material), fin)
    fish.scale.setScalar(size)
    group.add(fish)

    return { fish, fin }
  })

  group.visible = false

  return {
    group,
    update: (dt, camera, underwater, floorAt) => {
      const shown = rule.update(dt, camera.position.x, camera.position.z, underwater, floorAt)

      group.visible = shown.visible

      if (!shown.visible) {
        return
      }

      shown.fish.forEach((swimmer, index) => {
        const { fish, fin } = school[index]

        fish.visible = swimmer.visible
        fish.position.set(swimmer.x, swimmer.y, swimmer.z)
        fish.rotation.y = swimmer.heading
        fin.rotation.y = swimmer.tail
      })
    },
  }
}
