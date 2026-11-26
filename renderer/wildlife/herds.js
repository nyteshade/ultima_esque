// @ts-check

import * as THREE from 'three'
import { own } from '/shared/own.mjs'
import { GRAZER_LEGS, grazerLeg } from './grazer-gait.js'
import { buildGrazer } from './grazer.js'
import { createHerdRange, GRAZERS } from './herd-range.js'

/**
 * Creates the herds that graze the open country.
 *
 * Which squares of the map have a herd, and how each animal wanders, grazes, bolts and
 * beds down, is the rule in `herd-range.js`; this builds the animals and poses them.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {THREE.Scene} scene - Scene to add the herds to.
 * @returns {(dt: number, x: number, y: number, day?: number) => void} Call each frame
 *   with the frame time, the avatar's position in tiles, which doesn't need to be
 *   wrapped, and how much daylight there is, 0–1. In the dark the animals lie down.
 */
export function createHerds(world, sampler, scene) {
  const range = createHerdRange(world.manifest, sampler, Math.random)
  /** @type {Map<import('./herd-range.js').Herd, { group: THREE.Group, models: any[] }>} */
  const drawn = new Map()

  return (dt, x, y, day = 1) => {
    const herds = new Set(range(dt, x, y, day).values())

    for (const [herd, { group }] of drawn) {
      if (!herds.has(herd)) {
        scene.remove(group)
        drawn.delete(herd)
      }
    }

    for (const herd of herds) {
      if (!herd) {
        continue
      }

      if (!drawn.has(herd)) {
        const group = new THREE.Group()
        const kind = /** @type {any} */ (own(GRAZERS, herd.ground))
        const models = herd.animals.map((animal) => {
          const model = buildGrazer({ ...kind, size: animal.size })

          group.add(model.group)

          return model
        })

        scene.add(group)
        drawn.set(herd, { group, models })
      }

      herd.animals.forEach((animal, index) => {
        const model = /** @type {any} */ (drawn.get(herd)).models[index]

        model.group.position.set(animal.x, animal.y, animal.z)
        model.group.rotation.y = animal.heading

        for (let leg = 0; leg < GRAZER_LEGS; leg++) {
          model.legs[leg].rotation.x = grazerLeg(leg, animal.walking, animal.stride, animal.down)
        }

        model.neck.rotation.x = animal.neck
      })
    }
  }
}
