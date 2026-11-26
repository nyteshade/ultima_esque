// @ts-check

import * as THREE from 'three'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** Goods a stall may sell: a color, and whether they heap up round or lie flat. */
const GOODS = /** @type {[string, boolean][]} */ ([
  ['#d9a441', true], ['#7fae4c', true], ['#b5483a', true], ['#e6dfcf', false], ['#8a5a34', false],
  ['#c9853a', true], ['#5a4a7a', false],
])

/** @returns {Item} A market stall under an awning, its counter heaped with goods. */
export function stall(/** @type {number} */ x, /** @type {number} */ z, awning = '#b5483a') {
  const posts = [-1, 1].flatMap((sx) => [-1, 1].map((sz) =>
    part(new THREE.BoxGeometry(0.1, 2.3, 0.1), '#4f3a26', {
      x: x + sx * 1.3, y: 1.15, z: z + sz * 0.8, surface: 'wood',
    })))

  // What the stall sells is laid out in heaps along the counter: which goods, in which
  // order, depends on where the stall stands.
  const first = Math.abs(Math.round(x * 3 + z * 7))
  const wares = [-0.95, -0.32, 0.32, 0.95].flatMap((along, slot) => {
    const [color, round] = GOODS[(first + slot * 2) % GOODS.length]
    const heap = round
      ? new THREE.SphereGeometry(0.2, 7, 5)
      : new THREE.BoxGeometry(0.4, 0.22, 0.55)

    return [
      part(new THREE.BoxGeometry(0.5, 0.14, 0.7), '#a8935e', { x: x + along, y: 0.97, z }),
      part(heap, color, { x: x + along, y: 1.12, z, sy: round ? 0.7 : 1, rough: round ? 0.2 : 0 }),
    ]
  })

  return {
    parts: [
      part(new THREE.BoxGeometry(2.8, 0.9, 1.2), '#8a6a42', { x, y: 0.45, z, surface: 'wood', swap: true }),
      part(new THREE.BoxGeometry(3.1, 0.12, 2.1), awning, { x, y: 2.35, z, rx: 0.16 }),
      ...wares,
      part(new THREE.BoxGeometry(0.55, 0.5, 0.55), '#7a5c3c', {
        x: x - 1.9, y: 0.25, z: z + 0.5, surface: 'wood',
      }),
      part(new THREE.CylinderGeometry(0.3, 0.26, 0.75, 9), '#6b4a2e', {
        x: x + 1.95, y: 0.375, z: z + 0.3, surface: 'wood',
      }),
      ...posts,
    ],
    collider: { x, z, hw: 1.5, hd: 0.9 },
  }
}
