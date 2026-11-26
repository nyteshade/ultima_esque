// @ts-check

import * as THREE from 'three'
import { createCharacter } from '../character/character.js'
import { lampGlass } from '../models/glass.js'
import { createTownsfolkWalks } from './townsfolk-walks.js'

/**
 * Peoples an open-air place with townsfolk who stroll from one spot to another.
 *
 * Who they are and where they walk is decided by `createTownsfolkWalks`; this draws them.
 *
 * @param {import('three').Scene} scene - The place's scene.
 * @param {number} count - How many people.
 * @param {number} halfW - Half the place's width, in meters.
 * @param {number} halfD - Half the place's depth, in meters.
 * @param {(x: number, z: number) => boolean} blocked - True where nobody can stand.
 * @param {{ x: number, z: number }[]} [haunts] - Places people have reason to go: doors
 *   and market stalls. Most walks end near one of them.
 * @returns {{ update: (dt: number, day: number, visitor: { x: number, z: number }) => void,
 *   abroad: () => { x: number, z: number }[] }} Call `update` each frame with the frame
 *   time, how much daylight there is, 0–1, and where the visitor is. `abroad` gives the
 *   positions of everyone out in the streets right now.
 */
export function createTownsfolk(scene, count, halfW, halfD, blocked, haunts = []) {
  const walks = createTownsfolkWalks(count, halfW, halfD, blocked, haunts)
  const drawn = walks.people.map((person) => {
    const figure = createCharacter(/** @type {any} */ (person.look))
    const lantern = person.lantern
      ? new THREE.Mesh(new THREE.BoxGeometry(0.13, 0.19, 0.13), lampGlass)
      : null

    if (lantern) {
      lantern.position.set(0.31, 0.72, 0.16)
      figure.group.add(lantern)
    }

    figure.group.position.set(person.at.x, 0, person.at.z)
    scene.add(figure.group)

    return { figure, lantern }
  })

  return {
    abroad: walks.abroad,
    update: (dt, day, visitor) => {
      walks.update(dt, day, visitor)

      walks.people.forEach((person, index) => {
        const { figure, lantern } = drawn[index]

        figure.group.visible = person.out

        if (lantern) {
          lantern.visible = person.lit
        }

        if (!person.out) {
          return
        }

        figure.group.rotation.y = person.turn
        figure.group.position.set(person.at.x, 0, person.at.z)
        figure.animate(dt, person.speed, 'ground')
      })
    },
  }
}
