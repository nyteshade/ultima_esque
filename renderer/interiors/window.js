// @ts-check

import * as THREE from 'three'
import { part } from '../models/paint.js'
import { FACING, wallSpot } from './wall-spot.js'

export { FACING }

/**
 * Makes a function that places a box relative to a point on a wall, however the wall is
 * turned. Offsets are given as if the wall faced south: x along it, y up, z out of it.
 *
 * @param {number} x - The point's x, in meters.
 * @param {number} y - The point's y, in meters.
 * @param {number} z - The point's z, in meters.
 * @param {number} turn - Which way the wall faces, from `FACING`.
 * @returns {(w: number, h: number, d: number, color: string, lx: number, ly: number,
 *   lz: number, look?: import('../models/paint.js').Placement) => THREE.BufferGeometry}
 *   Places one painted box.
 */
export function onWall(x, y, z, turn) {
  return (w, h, d, color, lx, ly, lz, look = {}) => part(new THREE.BoxGeometry(w, h, d), color, {
    ...look,
    ...wallSpot(x, y, z, turn, lx, ly, lz),
    ry: turn,
  })
}

/**
 * A window set in a wall: glass behind a timber frame with a cross of glazing bars, on a
 * stone sill, with an optional pair of open shutters.
 *
 * @param {number} x - Center x on the wall's face, in meters.
 * @param {number} y - Center height, in meters.
 * @param {number} z - Center z on the wall's face, in meters.
 * @param {number} turn - Which way the wall faces, from `FACING`.
 * @param {{ w?: number, h?: number, lit?: boolean, shutters?: string }} [look] - Size,
 *   whether a lamp burns behind it after dark, and a shutter color to add shutters.
 * @returns {THREE.BufferGeometry[]} Painted parts. The pane is tagged in its `userData`
 *   as `glass`, so whoever builds the place can give panes their own material.
 */
export function windowParts(x, y, z, turn, look = {}) {
  const w = look.w ?? 0.9
  const h = look.h ?? 1.25
  const box = onWall(x, y, z, turn)
  const timber = '#5a4330'
  const wood = /** @type {const} */ ({ surface: 'wood' })
  const glass = box(w, h, 0.04, '#ffffff', 0, 0, 0.02)

  glass.userData.glass = look.lit === false ? 'dark' : 'lit'

  const parts = [
    glass,
    box(w + 0.18, 0.09, 0.12, timber, 0, h / 2 + 0.045, 0.05, { ...wood, swap: true }),
    box(w + 0.18, 0.09, 0.12, timber, 0, -h / 2 - 0.045, 0.05, { ...wood, swap: true }),
    box(0.09, h, 0.12, timber, -w / 2 - 0.045, 0, 0.05, wood),
    box(0.09, h, 0.12, timber, w / 2 + 0.045, 0, 0.05, wood),
    box(0.04, h, 0.07, timber, 0, 0, 0.05),
    box(w, 0.04, 0.07, timber, 0, h * 0.12, 0.05),
    box(w + 0.34, 0.08, 0.26, '#b9b3a6', 0, -h / 2 - 0.13, 0.1, { surface: 'stone' }),
  ]

  if (look.shutters) {
    for (const side of [-1, 1]) {
      parts.push(box(w * 0.5, h, 0.05, look.shutters, side * (w * 0.75 + 0.12), 0, 0.04, wood))
    }
  }

  return parts
}
