// @ts-check

import * as THREE from 'three'
import { createBirdFlock, FLOCK, GULL_COLOR, INLAND_COLOR } from './bird-flock.js'

/**
 * Creates a flock of birds that wheels in the sky near the camera.
 *
 * Each bird is a body with two wings that beat. Where the flock is, where each bird is in
 * it and how many are out comes from the rule in `bird-flock.js`; this draws them.
 *
 * @param {{ width: number, depth: number }} map - How far the map runs before it repeats,
 *   east and south, in meters.
 * @returns {{ group: THREE.Group, update: (dt: number, camera: THREE.Camera,
 *   out: number, coast?: number) => void }} The flock. `out` is how much of it is flying,
 *   0–1, and `coast` is 1 by the sea, where the birds are gulls.
 */
export function createBirds(map) {
  const group = new THREE.Group()
  const material = new THREE.MeshStandardMaterial({
    color: INLAND_COLOR, roughness: 0.8, side: THREE.DoubleSide,
  })
  const wingShape = new THREE.BufferGeometry()

  wingShape.setAttribute('position', new THREE.Float32BufferAttribute([
    0, 0, -0.12, 0.62, 0, 0.02, 0, 0, 0.14,
  ], 3))
  wingShape.computeVertexNormals()

  const birds = Array.from({ length: FLOCK }, () => {
    const bird = new THREE.Group()
    const body = new THREE.Mesh(new THREE.ConeGeometry(0.07, 0.36, 5), material)
    const wings = [-1, 1].map((side) => {
      const wing = new THREE.Mesh(wingShape, material)

      wing.scale.x = side
      bird.add(wing)

      return wing
    })

    body.rotation.x = Math.PI / 2
    bird.add(body)
    group.add(bird)

    return { bird, wings }
  })
  const flock = createBirdFlock(map)
  const inland = new THREE.Color(INLAND_COLOR)
  const gull = new THREE.Color(GULL_COLOR)

  return {
    group,
    update: (dt, camera, out, coast = 0) => {
      const { position } = camera
      const shown = flock(dt, position.x, position.y, position.z, out, coast)

      material.color.lerpColors(inland, gull, shown.shore)
      group.visible = shown.visible

      shown.birds.forEach((flier, index) => {
        const { bird, wings } = birds[index]

        bird.visible = flier.visible
        bird.position.set(flier.x, flier.y, flier.z)
        bird.rotation.y = flier.heading
        wings[0].rotation.z = -flier.flap
        wings[1].rotation.z = flier.flap
      })
    },
  }
}
