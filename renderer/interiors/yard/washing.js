// @ts-check

import * as THREE from 'three'
import { hashInts } from '/shared/rng.mjs'
import { part } from '../../models/paint.js'

/** @typedef {import('./common.js').Item} Item */

/** Colors of the things hung out to dry. */
const LINEN = ['#e9e4d6', '#d8cdb4', '#8a3b34', '#3f5f7a', '#e9e4d6', '#7a8a5a', '#d9c9a3']

/**
 * A washing line: two posts with a rope between them and the week's linen pegged along
 * it, shirts and sheets of different lengths.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {number} [span] - Distance between the posts along x, in meters.
 * @returns {Item} The line. It is walked round, not through.
 */
export function washing(x, z, span = 5) {
  const pieces = Math.floor(span / 0.75)
  const linen = Array.from({ length: pieces }, (_, i) => {
    const key = hashInts(Math.round(x * 3) + i, Math.round(z * 3), 881)
    const wide = 0.42 + (key % 5) * 0.06
    const long = 0.5 + (key % 7) * 0.11
    const along = -span / 2 + 0.55 + i * ((span - 1.1) / Math.max(1, pieces - 1))

    // The rope sags toward the middle, and everything hangs from it.
    const sag = 0.16 * (1 - (2 * along / span) ** 2)

    return part(new THREE.BoxGeometry(wide, long, 0.025), LINEN[key % LINEN.length], {
      x: x + along, y: 1.86 - sag - long / 2, z, rx: ((key % 9) - 4) * 0.02,
    })
  })

  return {
    parts: [
      part(new THREE.CylinderGeometry(0.05, 0.06, 2.0, 6), '#5f4630', {
        x: x - span / 2, y: 1.0, z, surface: 'bark',
      }),
      part(new THREE.CylinderGeometry(0.05, 0.06, 2.0, 6), '#5f4630', {
        x: x + span / 2, y: 1.0, z, surface: 'bark',
      }),
      part(new THREE.CylinderGeometry(0.012, 0.012, span, 4), '#b5a47c', {
        x, y: 1.82, z, rz: Math.PI / 2,
      }),
      ...linen,
    ],
    collider: { x, z, hw: span / 2 + 0.1, hd: 0.12 },
  }
}
