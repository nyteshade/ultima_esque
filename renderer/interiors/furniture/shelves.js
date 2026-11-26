// @ts-check

import { DARK_WOOD, WOOD } from './common.js'
import { onWall } from '../window.js'

/** @typedef {import('./common.js').Item} Item */

/**
 * A set of shelves against a wall, with jars, bowls and books on them.
 *
 * @param {number} x - Where its back meets the wall, in meters.
 * @param {number} z - Where its back meets the wall, in meters.
 * @param {number} turn - Which way the wall faces, from `FACING` in `../window.js`.
 * @returns {Item} The shelves.
 */
export function shelves(x, z, turn) {
  const at = onWall(x, 0, z, turn)
  const wares = ['#b5652e', '#d8c9a3', '#6a7f5a', '#8a3b34', '#c9a24a', '#5a6f8a']
  const goods = [0.55, 1.05, 1.55].flatMap((y, row) =>
    [-0.5, -0.17, 0.17, 0.5].map((lx, i) =>
      at(0.16, 0.14 + ((i + row) % 3) * 0.06, 0.16, wares[(i + row * 2) % wares.length], lx,
        y + 0.1 + ((i + row) % 3) * 0.03, 0.18)))
  const deep = Math.abs(Math.cos(turn)) > 0.5

  return {
    parts: [
      at(0.06, 1.9, 0.34, DARK_WOOD, -0.72, 0.95, 0.17, { surface: 'wood' }),
      at(0.06, 1.9, 0.34, DARK_WOOD, 0.72, 0.95, 0.17, { surface: 'wood' }),
      ...[0.5, 1.0, 1.5, 1.88].map((y) =>
        at(1.5, 0.05, 0.34, WOOD, 0, y, 0.17, { surface: 'wood', swap: true })),
      ...goods,
    ],
    collider: {
      x: x + Math.sin(turn) * 0.17,
      z: z + Math.cos(turn) * 0.17,
      hw: deep ? 0.75 : 0.17,
      hd: deep ? 0.17 : 0.75,
    },
  }
}
