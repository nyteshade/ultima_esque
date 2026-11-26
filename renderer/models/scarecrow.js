// @ts-check

import * as THREE from 'three'
import { model, part } from './paint.js'

/**
 * Builds a scarecrow: a post and a crossbar dressed in a ragged smock, with a sack for a
 * head, a straw hat and straw sticking out at the cuffs.
 *
 * @returns {THREE.BufferGeometry} The scarecrow, standing on y = 0 and facing +z.
 */
export function buildScarecrow() {
  const post = '#5a4630'
  const straw = '#d2b45a'
  const cuffs = [-1, 1].flatMap((side) => [-0.12, 0, 0.12].map((spread) =>
    part(new THREE.CylinderGeometry(0.012, 0.012, 0.3, 4), straw, {
      x: side * 0.86, y: 1.42 + spread, z: 0, rz: Math.PI / 2 + spread * 2 * side,
    })))

  return model([
    part(new THREE.CylinderGeometry(0.04, 0.05, 2.0, 6), post, { y: 1.0, surface: 'bark' }),
    part(new THREE.CylinderGeometry(0.03, 0.03, 1.6, 6), post, { y: 1.42, rz: Math.PI / 2 }),
    part(new THREE.BoxGeometry(0.5, 0.7, 0.2), '#6f6a8a', { y: 1.2, rough: 0.05 }),
    part(new THREE.BoxGeometry(1.36, 0.2, 0.18), '#6f6a8a', { y: 1.42, rough: 0.05 }),
    part(new THREE.SphereGeometry(0.15, 8, 6), '#c9b58a', { y: 1.74, sy: 1.15 }),
    part(new THREE.CylinderGeometry(0.3, 0.32, 0.03, 10), straw, { y: 1.86 }),
    part(new THREE.ConeGeometry(0.16, 0.2, 8), straw, { y: 1.97 }),
    ...cuffs,
  ])
}
