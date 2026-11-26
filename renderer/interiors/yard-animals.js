// @ts-check

import { buildGrazer } from '../wildlife/grazer.js'
import { buildHen } from '../wildlife/hen.js'
import { createYardFlock, FEATHERS } from './yard-flock.js'

/**
 * Puts animals in a village: hens that peck and scuttle about, and a few sheep that
 * drift across the green. At night the hens go in to roost and the sheep lie down.
 *
 * What each does is decided by `createYardFlock`; this draws them.
 *
 * @param {import('three').Scene} scene - The place's scene.
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nothing can stand.
 * @param {() => number} [random] - Gives a number from 0 up to 1 each time it is called.
 * @returns {(dt: number, day?: number) => void} Call each frame with the frame time and
 *   how much daylight there is, 0–1.
 */
export function createYardAnimals(scene, halfW, halfD, blocked, random = Math.random) {
  const flock = createYardFlock(halfW, halfD, blocked, random)
  const drawn = flock.animals.map((animal, index) => {
    const sheep = animal.hen
      ? null
      : buildGrazer({ coat: '#d9d4c6', belly: '#efeadf', size: 0.7, horns: false })
    const group = sheep ? sheep.group : buildHen(FEATHERS[index % FEATHERS.length])

    scene.add(group)

    return { group, sheep }
  })

  return (dt, day = 1) => {
    flock.update(dt, day)

    flock.animals.forEach((animal, index) => {
      const { group, sheep } = drawn[index]

      group.visible = animal.shown
      group.position.set(animal.x, animal.y, animal.z)
      group.rotation.y = animal.turn

      if (sheep) {
        sheep.legs.forEach((leg, at) => {
          leg.rotation.x = animal.legs[at]
        })
        sheep.neck.rotation.x = animal.neck
      }
      else {
        group.rotation.x = animal.nod
      }
    })
  }
}
