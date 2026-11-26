// @ts-check

import * as THREE from 'three'
import { hashInts } from '/shared/rng.mjs'
import { part } from '../../models/paint.js'
import { placeSide } from '../place-side.js'

/** @typedef {import('./common.js').Item} Item */

/** Side of one paving stone, in meters. */
const STONE = 1.6

/**
 * A strip of paving, laid in courses of stones that break joint from one course to the
 * next and are none of them quite the same color. It lies flat and doesn't block anyone.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Middle, in meters.
 * @param {number} w - Width along x, in meters.
 * @param {number} d - Depth along z, in meters.
 * @param {string} [color] - Color of the stone.
 * @returns {Item} The paving.
 */
export function paving(x, z, w, d, color = '#b3a98f') {
  placeSide(w, 'A paving\'s width')
  placeSide(d, 'A paving\'s depth')

  const base = new THREE.Color(color)
  const courses = Math.max(1, Math.round(d / STONE))
  const deep = d / courses
  const stones = []

  for (let course = 0; course < courses; course++) {
    const across = Math.max(1, Math.round(w / STONE))
    const wide = w / across
    const shift = course % 2 === 0 ? 0 : wide / 2

    // Alternate courses start with a half stone, so the joints don't line up.
    for (let i = -1; i < across; i++) {
      const left = Math.max(-w / 2, -w / 2 + i * wide + shift)
      const right = Math.min(w / 2, -w / 2 + (i + 1) * wide + shift)

      if (right - left < 0.05) {
        continue
      }

      const worn = 0.86 + 0.24 * (hashInts(i, course, Math.round(x * 3 + z * 7)) / 4294967296)

      stones.push(part(
        new THREE.BoxGeometry(right - left - 0.05, 0.06, deep - 0.05),
        `#${base.clone().multiplyScalar(worn).getHexString()}`,
        { x: x + (left + right) / 2, y: 0.03, z: z - d / 2 + (course + 0.5) * deep },
      ))
    }
  }

  return {
    parts: [
      part(new THREE.BoxGeometry(w, 0.02, d), '#6f695c', { x, y: 0.01, z }),
      ...stones,
    ],
    paved: { x, z, hw: w / 2, hd: d / 2 },
  }
}
