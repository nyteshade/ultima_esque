// @ts-check

import * as THREE from 'three'
import { lampGlass } from '../models/glass.js'
import { model, modelMaterial, part } from '../models/paint.js'
import { createShipCourses, STERN_LANTERN } from './ship-courses.js'

/**
 * Builds a small sailing ship: a hull, a deck, a mast and one square sail. It floats
 * with its waterline at y = 0 and sails toward +z.
 *
 * @returns {THREE.BufferGeometry} The model.
 */
function buildShip() {
  const timber = '#6a4a2e'

  return model([
    part(new THREE.CapsuleGeometry(1.25, 5.4, 4, 10), timber, {
      y: 0.25, rx: Math.PI / 2, sy: 0.62, surface: 'wood',
    }),
    part(new THREE.BoxGeometry(2.0, 0.12, 5.8), '#8a6a44', { y: 0.86, surface: 'wood', swap: true }),
    part(new THREE.BoxGeometry(1.5, 0.9, 1.6), timber, { y: 1.3, z: -2.6, surface: 'wood' }),
    part(new THREE.CylinderGeometry(0.09, 0.12, 7, 7), '#4f3a26', { y: 4.3, z: 0.3 }),
    part(new THREE.CylinderGeometry(0.06, 0.06, 4.2, 6), '#4f3a26', {
      y: 6.6, z: 0.42, rz: Math.PI / 2,
    }),
    part(new THREE.BoxGeometry(3.9, 3.9, 0.06), '#e9e2cf', { y: 4.6, z: 0.5 }),
  ])
}

/**
 * Puts ships on the sea.
 *
 * Where a ship appears, how it sails and when it is dropped is the rule in
 * `ship-courses.js`; this builds the ships and sets each where the rule has it.
 *
 * @param {import('/shared/world-loader.mjs').World} world - The loaded world.
 * @param {import('/shared/world-sampler.mjs').WorldSampler} sampler - World lookups.
 * @param {THREE.Scene} scene - Scene to add the ships to.
 * @param {(x: number, z: number) => void} wake - Called with a point astern of a ship
 *   under way, in meters, each time its wake should spread a new ring.
 * @param {import('../sea.js').Sea} sea - The sea at this moment: a ship floats in its
 *   surface.
 * @returns {(dt: number, x: number, y: number, wind: number) => void} Call each frame
 *   with the frame time, the avatar's position in tiles and how hard the wind is
 *   blowing, 0–1.
 */
export function createShips(world, sampler, scene, wake, sea) {
  const courses = createShipCourses(world.manifest, sampler)
  const hull = buildShip()
  const sternLight = new THREE.BoxGeometry(0.28, 0.36, 0.28)
  /** @type {Map<number, THREE.Mesh>} */
  const meshes = new Map()

  return (dt, x, y, wind) => {
    const { ships, wakes } = courses(dt, x, y, wind, sea)
    const afloat = new Set(ships.map((ship) => ship.id))

    for (const [id, mesh] of meshes) {
      if (!afloat.has(id)) {
        scene.remove(mesh)
        meshes.delete(id)
      }
    }

    for (const [wx, wz] of wakes) {
      wake(wx, wz)
    }

    for (const ship of ships) {
      let mesh = meshes.get(ship.id)

      if (!mesh) {
        const lantern = new THREE.Mesh(sternLight, lampGlass)

        mesh = new THREE.Mesh(hull, modelMaterial)
        // A lantern hangs at the stern: dark glass by day, a point of light at night.
        lantern.position.set(STERN_LANTERN[0], STERN_LANTERN[1], STERN_LANTERN[2])
        mesh.add(lantern)
        mesh.castShadow = true
        scene.add(mesh)
        meshes.set(ship.id, mesh)
      }

      mesh.position.set(ship.px, ship.py, ship.pz)
      mesh.rotation.set(ship.pitch, ship.heading, ship.roll, 'YXZ')
    }
  }
}
