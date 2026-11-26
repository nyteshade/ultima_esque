// @ts-check

import * as THREE from 'three'
import { part } from '../models/paint.js'
import { DEFENDED, GATE_WIDTH, merlons, YARD_WALL_THICK, yardWalls } from './yard-sizes.js'

export { GATE_WIDTH }

/**
 * Builds the shell of an open-air place: the ground, a wall all the way round with a
 * gateway in its south side, and a tower on each corner. A high wall has a toothed
 * parapet and a square tower to either side of the gate.
 *
 * The place is centered on the origin with its ground at y = 0. The gate is in the wall
 * at positive z.
 *
 * @param {object} yard
 * @param {number} yard.w - Width along x, in meters.
 * @param {number} yard.d - Depth along z, in meters.
 * @param {number} yard.h - Wall height, in meters.
 * @param {string} yard.wall - Wall color.
 * @param {string} yard.floor - Ground color.
 * @returns {THREE.BufferGeometry[]} Painted parts.
 */
export function buildYardShell({ w, d, h, wall, floor }) {
  const thick = YARD_WALL_THICK
  /**
   * @param {{ w: number, d: number, x: number, z: number }} wallStretch - One stretch of
   *   wall: its size and middle, in meters.
   * @returns {THREE.BufferGeometry[]} The stretch, with its parapet.
   */
  const stretch = ({ w: sw, d: sd, x, z }) => {
    const { along, span, offsets } = merlons(sw, sd, h)
    const teeth = offsets.map((offset) =>
      part(new THREE.BoxGeometry(along ? span : sw, 0.8, along ? sd : span), wall, {
        x: x + (along ? offset : 0), y: h + 0.4, z: z + (along ? 0 : offset), surface: 'masonry',
      }))

    return [
      part(new THREE.BoxGeometry(sw, h, sd), wall, {
        x, y: h / 2, z, surface: 'masonry', swap: true, repeat: Math.max(sw, sd) / 3,
      }),
      ...teeth,
    ]
  }
  // A defended place has a square tower to either side of its gate.
  const gatehouse = h >= DEFENDED
    ? [-1, 1].flatMap((sx) => [
      part(new THREE.BoxGeometry(3.4, h * 1.35, 3.4), wall, {
        x: sx * (GATE_WIDTH / 2 + 1.7),
        y: h * 0.675,
        z: d / 2,
        surface: 'masonry',
        swap: true,
        repeat: 2,
      }),
      part(new THREE.BoxGeometry(3.9, 0.5, 3.9), wall, {
        x: sx * (GATE_WIDTH / 2 + 1.7), y: h * 1.35 + 0.25, z: d / 2, surface: 'masonry',
      }),
    ])
    : []
  const towers = [-1, 1].flatMap((sx) => [-1, 1].flatMap((sz) => [
    part(new THREE.CylinderGeometry(2.2, 2.4, h * 1.5, 12), wall, {
      x: sx * w / 2, y: h * 0.75, z: sz * d / 2, surface: 'masonry', swap: true, repeat: 4,
    }),
    part(new THREE.ConeGeometry(2.7, 3, 12), '#6a2f3f', { x: sx * w / 2, y: h * 1.5 + 1.5, z: sz * d / 2 }),
  ]))

  return [
    part(new THREE.BoxGeometry(w + 40, 0.4, d + 40), floor, { y: -0.2 }),
    ...yardWalls(w, d).flatMap(stretch),
    part(new THREE.BoxGeometry(GATE_WIDTH + 2, 1.2, thick * 1.4), wall, { y: h + 0.6, z: d / 2 }),
    ...gatehouse,
    ...towers,
  ]
}
