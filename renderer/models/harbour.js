// @ts-check

import * as THREE from 'three'
import { PIER_LENGTH } from '../harbour-site.js'
import { model, part } from './paint.js'

export { PIER_LENGTH }

/**
 * Builds a timber pier with a rowing boat moored alongside. The pier starts at the origin
 * and runs out along +z, with its deck a little above the water at y = 0.
 *
 * @returns {THREE.BufferGeometry} The model.
 */
export function buildHarbour() {
  const timber = '#7a5c3c'
  const dark = '#4f3a26'
  const posts = []

  for (let z = 1; z <= PIER_LENGTH; z += 3) {
    for (const side of [-1, 1]) {
      posts.push(part(new THREE.CylinderGeometry(0.14, 0.16, 4, 6), dark, {
        x: side * 1.05, y: -1.2, z, surface: 'bark',
      }))
    }
  }

  return model([
    part(new THREE.BoxGeometry(2.3, 0.18, PIER_LENGTH + 2), timber, {
      y: 0.62, z: PIER_LENGTH / 2 - 1, surface: 'wood', repeat: PIER_LENGTH / 3,
    }),
    ...posts,
    part(new THREE.CapsuleGeometry(0.62, 2.6, 4, 10), '#6a4a2e', {
      x: 2.3, y: 0.05, z: PIER_LENGTH - 4, rx: Math.PI / 2, sy: 0.55, surface: 'wood',
    }),
    part(new THREE.BoxGeometry(0.95, 0.12, 2.9), '#3a2a1c', { x: 2.3, y: 0.3, z: PIER_LENGTH - 4 }),
    part(new THREE.BoxGeometry(1.1, 0.06, 0.28), timber, { x: 2.3, y: 0.34, z: PIER_LENGTH - 4.6 }),
    part(new THREE.BoxGeometry(1.1, 0.06, 0.28), timber, { x: 2.3, y: 0.34, z: PIER_LENGTH - 3.2 }),
    part(new THREE.CylinderGeometry(0.03, 0.03, 2.6, 5), dark, {
      x: 2.9, y: 0.42, z: PIER_LENGTH - 3.9, rx: Math.PI / 2, rz: 0.25,
    }),
    // What is waiting to be loaded: a barrel, a couple of crates, a coil of rope and a
    // mooring post with a line down to the boat.
    part(new THREE.CylinderGeometry(0.3, 0.27, 0.8, 10), '#7a5a36', {
      x: -0.65, y: 1.11, z: 3.2, surface: 'wood',
    }),
    part(new THREE.TorusGeometry(0.3, 0.02, 4, 12), '#3a3632', {
      x: -0.65, y: 1.3, z: 3.2, rx: Math.PI / 2,
    }),
    part(new THREE.BoxGeometry(0.7, 0.55, 0.7), '#8a6a42', {
      x: 0.6, y: 0.99, z: 6.4, ry: 0.3, surface: 'wood',
    }),
    part(new THREE.BoxGeometry(0.5, 0.4, 0.5), '#96764c', {
      x: 0.5, y: 1.46, z: 6.35, ry: -0.2, surface: 'wood',
    }),
    part(new THREE.TorusGeometry(0.22, 0.05, 5, 12), '#b5a47c', {
      x: -0.6, y: 0.76, z: PIER_LENGTH - 6, rx: Math.PI / 2,
    }),
    part(new THREE.TorusGeometry(0.17, 0.05, 5, 12), '#b5a47c', {
      x: -0.6, y: 0.84, z: PIER_LENGTH - 6, rx: Math.PI / 2,
    }),
    part(new THREE.CylinderGeometry(0.09, 0.11, 0.6, 6), dark, {
      x: 1.0, y: 1.0, z: PIER_LENGTH - 4, surface: 'bark',
    }),
    part(new THREE.CylinderGeometry(0.02, 0.02, 1.45, 4), '#b5a47c', {
      x: 1.55, y: 0.72, z: PIER_LENGTH - 4, rz: -1.05,
    }),
  ])
}
