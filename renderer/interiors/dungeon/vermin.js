// @ts-check

import * as THREE from 'three'
import { createVerminRun } from './vermin-run.js'

/**
 * Fills a dungeon level with the small things that live in the dark: bats that circle
 * under the roof of each chamber, and rats that scurry along the floor and stop to sniff.
 *
 * @param {THREE.Scene} scene - The level's scene.
 * @param {{ x: number, z: number }[]} dens - Middles of the chambers, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nothing can go.
 * @param {number} seed - The level's seed.
 * @param {() => number} [random] - Gives a number from 0 up to 1 each time it is called.
 * @returns {(dt: number) => void} Call each frame.
 */
export function createVermin(scene, dens, blocked, seed, random = Math.random) {
  const run = createVerminRun(dens, blocked, seed, random)
  const hide = new THREE.MeshStandardMaterial({ color: '#2a2622', roughness: 0.9, side: THREE.DoubleSide })
  const wing = new THREE.BufferGeometry()

  wing.setAttribute('position', new THREE.Float32BufferAttribute([
    0, 0, -0.06, 0.28, 0, 0, 0, 0, 0.08,
  ], 3))
  wing.computeVertexNormals()

  const bats = run.bats.map(() => {
    const bat = new THREE.Group()
    const wings = [-1, 1].map((side) => {
      const half = new THREE.Mesh(wing, hide)

      half.scale.x = side
      bat.add(half)

      return half
    })

    bat.add(new THREE.Mesh(new THREE.SphereGeometry(0.05, 6, 5), hide))
    scene.add(bat)

    return { bat, wings }
  })
  const rats = run.rats.map((rat) => {
    const group = new THREE.Group()
    const body = new THREE.Mesh(new THREE.CapsuleGeometry(0.06, 0.16, 3, 6), hide)
    const tail = new THREE.Mesh(new THREE.CylinderGeometry(0.008, 0.012, 0.22, 4), hide)

    body.rotation.x = Math.PI / 2
    body.position.y = 0.07
    tail.rotation.x = Math.PI / 2
    tail.position.set(0, 0.06, -0.24)
    group.add(body, tail)
    // In its chamber from the first, and facing its way: a rat sits a while before it
    // first runs, and must not sit at the middle of the level meanwhile.
    group.position.set(rat.x, 0, rat.z)
    group.rotation.y = rat.turn
    scene.add(group)

    return group
  })

  return (dt) => {
    run.update(dt)

    run.bats.forEach((bat, index) => {
      const { bat: group, wings } = bats[index]

      group.position.set(bat.x, bat.y, bat.z)
      group.rotation.y = bat.turn
      wings[0].rotation.z = -bat.flap
      wings[1].rotation.z = bat.flap
    })

    run.rats.forEach((rat, index) => {
      rats[index].position.set(rat.x, 0, rat.z)
      rats[index].rotation.y = rat.turn
    })
  }
}
