// @ts-check

import { DARK_WOOD, box } from './common.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A rack of spears standing against the north wall, with a row of round shields
 * leaning at its foot.
 *
 * @param {number} x - Middle, in meters.
 * @param {number} z - Position of the wall face, in meters.
 * @returns {Item} The rack.
 */
export function rack(x, z) {
  const spears = [-0.6, -0.3, 0, 0.3, 0.6].flatMap((along) => [
    box(0.05, 2.3, 0.05, '#7a5c3c', { x: x + along, y: 1.15, z: z + 0.22, rx: -0.08 }),
    box(0.08, 0.26, 0.03, '#b9bcc2', { x: x + along, y: 2.38, z: z + 0.12 }),
  ])
  const shields = [-0.45, 0.45].map((along, index) =>
    box(0.7, 0.7, 0.06, index === 0 ? '#6a2f3f' : '#2f4f6a', {
      x: x + along, y: 0.42, z: z + 0.42, rx: -0.35,
    }))

  return {
    parts: [
      box(1.7, 0.1, 0.12, DARK_WOOD, { x, y: 1.5, z: z + 0.1, surface: 'wood', swap: true }),
      box(1.7, 0.1, 0.3, DARK_WOOD, { x, y: 0.1, z: z + 0.2, surface: 'wood', swap: true }),
      ...spears,
      ...shields,
    ],
    collider: { x, z: z + 0.3, hw: 0.9, hd: 0.35 },
  }
}
