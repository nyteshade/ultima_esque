// @ts-check

import * as THREE from 'three'
import { createRabbitWarren, RABBIT_COATS, WARREN, WINTER_COAT } from './rabbit-warren.js'

/**
 * Builds a rabbit: a rounded body, a head with two long ears and a white scut.
 *
 * @param {string} coat - Color of its fur.
 * @returns {{ group: THREE.Group, ears: THREE.Mesh[], fur: THREE.MeshStandardMaterial }}
 *   The rabbit, sitting on y = 0 and facing +z, its ears, and the material of its coat.
 */
function buildRabbit(coat) {
  const group = new THREE.Group()
  const fur = new THREE.MeshStandardMaterial({ color: coat, roughness: 1 })
  const white = new THREE.MeshStandardMaterial({ color: '#efece4', roughness: 1 })
  const body = new THREE.Mesh(new THREE.SphereGeometry(0.13, 8, 6), fur)
  const head = new THREE.Mesh(new THREE.SphereGeometry(0.075, 8, 6), fur)
  const scut = new THREE.Mesh(new THREE.SphereGeometry(0.04, 6, 5), white)
  const ears = [-1, 1].map((side) => {
    const ear = new THREE.Mesh(new THREE.CapsuleGeometry(0.018, 0.11, 2, 5), fur)

    ear.position.set(side * 0.035, 0.34, 0.1)
    ear.rotation.x = -0.25

    return ear
  })

  body.position.y = 0.13
  body.scale.set(0.85, 0.85, 1.3)
  head.position.set(0, 0.24, 0.14)
  scut.position.set(0, 0.14, -0.17)
  group.add(body, head, scut, ...ears)
  group.traverse((child) => {
    child.castShadow = true
  })

  return { group, ears, fur }
}

/**
 * Puts rabbits in the grass around the avatar.
 *
 * A rabbit sits and nibbles, shuffling a step now and then. Come too close and it bolts
 * in long hops straight away from you, and sits up again once it feels safe. Rabbits
 * are out by day and at dusk, in dry weather, and keep to open country. In the far north
 * and south they are white. Where each is and what it does is the rule in
 * `rabbit-warren.js`; this draws them.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {THREE.Scene} scene - Scene to add the rabbits to.
 * @param {(x: number, y: number) => boolean} blocked - True where nothing can stand, in
 *   tiles: water, walls, trees, boulders and hedges.
 * @returns {(dt: number, x: number, z: number, out: number) => void} Call each frame with
 *   the avatar's position in meters and how willing rabbits are to be out, 0–1.
 */
export function createRabbits(world, sampler, scene, blocked) {
  const warren = createRabbitWarren(world.manifest, sampler, blocked, Math.random)
  const models = Array.from({ length: WARREN }, (_, index) => {
    const coat = RABBIT_COATS[index % RABBIT_COATS.length]
    const model = buildRabbit(coat)

    model.group.visible = false
    scene.add(model.group)

    return { ...model, coat, white: false }
  })

  return (dt, x, z, out) => {
    warren(dt, x, z, out).forEach((rabbit, index) => {
      const model = models[index]

      if (rabbit.white !== model.white) {
        model.white = rabbit.white
        model.fur.color.set(rabbit.white ? WINTER_COAT : model.coat)
      }

      model.group.visible = rabbit.visible

      if (!rabbit.visible) {
        return
      }

      model.group.position.set(rabbit.x, rabbit.y, rabbit.z)
      model.group.rotation.set(rabbit.tilt, rabbit.turn, 0, 'YXZ')

      for (const ear of model.ears) {
        ear.rotation.x = rabbit.ears
      }
    })
  }
}
