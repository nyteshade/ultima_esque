// @ts-check

import * as THREE from 'three'
import { createCharacter } from '../character/character.js'
import { lampGlass } from '../models/glass.js'
import { createResidentDays } from './resident-days.js'

const POLE = new THREE.MeshStandardMaterial({ color: '#5a4630', roughness: 0.9 })
const GOLD = new THREE.MeshStandardMaterial({
  color: '#d9b24a', roughness: 0.3, metalness: 0.9, side: THREE.DoubleSide,
})
const STEEL = new THREE.MeshStandardMaterial({ color: '#b9bec4', roughness: 0.35, metalness: 0.8 })

/**
 * Makes what someone carries or wears for their post: a guard's halberd, grounded at the
 * right hand, with a lantern in the left, a keeper's staff or a lord's crown. Most people
 * have nothing.
 *
 * @param {string} [trade] - Their post.
 * @returns {THREE.Mesh[]} The pieces, placed for a standing figure facing +z.
 */
function toolsOf(trade) {
  if (trade === 'guard') {
    const shaft = new THREE.Mesh(new THREE.CylinderGeometry(0.022, 0.026, 2.4, 6), POLE)
    const blade = new THREE.Mesh(new THREE.ConeGeometry(0.07, 0.34, 4), STEEL)
    const axe = new THREE.Mesh(new THREE.BoxGeometry(0.22, 0.2, 0.02), STEEL)

    shaft.position.set(0.34, 1.2, 0.12)
    blade.position.set(0.34, 2.56, 0.12)
    axe.position.set(0.44, 2.2, 0.12)

    // In the other hand, a lantern for the night watch: dark glass by day.
    const lantern = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.17, 0.11), lampGlass)
    const handle = new THREE.Mesh(new THREE.TorusGeometry(0.05, 0.008, 4, 8), STEEL)

    lantern.position.set(-0.3, 0.72, 0.1)
    handle.position.set(-0.3, 0.83, 0.1)

    return [shaft, blade, axe, lantern, handle]
  }

  if (trade === 'lord') {
    const band = new THREE.Mesh(new THREE.CylinderGeometry(0.125, 0.125, 0.05, 12, 1, true), GOLD)
    const points = [0, 1, 2, 3, 4, 5].map((n) => {
      const point = new THREE.Mesh(new THREE.ConeGeometry(0.022, 0.07, 4), GOLD)

      point.position.set(Math.sin(n * Math.PI / 3) * 0.122, 1.87, Math.cos(n * Math.PI / 3) * 0.122)

      return point
    })

    band.position.y = 1.815

    return [band, ...points]
  }

  if (trade === 'keeper') {
    const staff = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.028, 1.9, 6), POLE)

    staff.position.set(0.34, 0.95, 0.12)

    return [staff]
  }

  return []
}

/**
 * Brings to life the people a place's plan puts in it.
 *
 * How each keeps their day (when they are here, when abed, which way they turn) is
 * decided by `createResidentDays`; this draws them, and takes whoever is away or abed
 * out of the way.
 *
 * @param {import('three').Scene} scene - The place's scene.
 * @param {import('./furniture.js').Item[]} items - Everything in the place's plan.
 * @returns {{ update: (dt: number, air: import('../atmosphere.js').Air,
 *   visitor: { x: number, z: number }) => void,
 *   awake: () => { x: number, z: number, trade?: string }[] }} Call `update` each frame
 *   with the frame time, the sky and where the visitor is. `awake` lists where the people
 *   who can be spoken to are, in meters, and the post each keeps.
 */
export function createResidents(scene, items) {
  const peopled = items.filter((item) => item.person)
  const days = createResidentDays(peopled.map((item) => {
    const person = /** @type {NonNullable<typeof item.person>} */ (item.person)

    return { ...person, girth: item.collider?.hw ?? 0 }
  }))
  const drawn = peopled.map((item) => {
    const person = /** @type {NonNullable<typeof item.person>} */ (item.person)
    const figure = createCharacter(person.palette)

    figure.group.position.set(
      person.x,
      // A sitter's thighs rest on the seat.
      person.seat === undefined ? 0 : figure.seatedAt(person.seat),
      person.z,
    )
    figure.group.rotation.y = person.turn

    // Hung on the body, not the figure as a whole, so they sit down with a sitter.
    const tools = toolsOf(person.trade)

    for (const piece of tools) {
      figure.group.children[0].add(piece)
    }

    scene.add(figure.group)

    return { figure, tools, y: figure.group.position.y, collider: item.collider }
  })

  return {
    update: (dt, air, visitor) => {
      days.update(dt, air, visitor)

      days.residents.forEach((resident, index) => {
        const { figure, tools, y, collider } = drawn[index]

        figure.group.visible = !resident.away

        if (collider) {
          collider.hw = resident.hw
        }

        if (resident.away) {
          return
        }

        // Nobody takes a halberd to bed.
        for (const piece of tools) {
          piece.visible = !resident.asleep
        }

        if (resident.lying && resident.bedAt) {
          figure.group.position.set(resident.bedAt.x, resident.bedAt.y, resident.bedAt.z)
          figure.group.rotation.set(-Math.PI / 2, 0, 0)
          figure.animate(dt, 0, 'ground')

          return
        }

        figure.group.position.set(resident.x, y, resident.z)
        figure.group.rotation.x = 0
        figure.group.rotation.y = resident.facing
        figure.animate(dt, 0, resident.seated ? 'sitting' : 'ground')
      })
    },
    awake: days.awake,
  }
}
