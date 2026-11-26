// @ts-check

import { mulberry32 } from '/shared/rng.mjs'
import {
  barrel, bed, bench, candle, cat, crate, hearth, person, rug, sconce, shelves, stool, table,
  tableware,
} from '../furniture.js'
import { FACING } from '../window.js'

const BLANKETS = ['#8a3b34', '#3f5f7a', '#4a6a4a', '#7a5a8a', '#b08a3a']
const TUNICS = ['#8a7a4a', '#7a4a3a', '#4a6a4a', '#5a4a7a', '#3f5f7a', '#6a6a6a']
const HAIR = ['#2a2018', '#4a3324', '#7a5a34', '#b08a4a', '#8a8a8a']

/**
 * A cottage: one room with a bed, a table and a fire.
 *
 * Its seed decides which side the bed is on, the colors of the walls, blanket and rug,
 * whether the household keeps a barrel or a stack of crates, whether anyone is home and
 * what they look like, so the houses along a street are not all one house.
 *
 * @param {number} [seed] - The cottage's seed.
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function cottage(seed = 1) {
  const rng = mulberry32(seed)
  const side = rng() < 0.5 ? -1 : 1
  const pick = (/** @type {string[]} */ list) => list[Math.floor(rng() * list.length)]
  const roomy = rng() < 0.4
  const w = roomy ? 9.5 : 8
  const edge = w / 2

  return {
    title: 'cottage',
    w,
    d: roomy ? 8 : 7,
    h: 3.6,
    wall: pick(['#c8b996', '#d8cdb4', '#bfb08c']),
    floor: pick(['#7d6a4c', '#86704e', '#6f5d44']),
    planks: true,
    items: [
      hearth(1.6 * side, -(roomy ? 3.4 : 2.9), 2.2),
      bed(-3.0 * side, -1.9, pick(BLANKETS)),
      rug(-0.6 * side, 0.4, 2.6, 1.8, pick(BLANKETS)),
      table(2.2 * side, 0.6, 1.6, 1.0),
      bench(2.2 * side, 1.5, 1.5),
      rng() < 0.5 ? barrel(-3.3 * side, 2.6) : crate(-3.2 * side, 2.5),
      candle(2.2 * side, 0.6),
      tableware(2.2 * side + 0.45, 0.85, true),
      stool(0.9 * side, 0.7),
      ...(rng() < 0.55
        ? [cat(1.6 * side + 0.9, -(roomy ? 3.4 : 2.9) + 1.5, pick(['#3a3430', '#b8743a', '#d9d4c6']))]
        : []),
      shelves(side * (edge - 0.01), -1.4, side > 0 ? FACING.west : FACING.east),
      ...(rng() < 0.75
        ? [person(-0.4 * side, -1.2, 0.2 * side, {
          tunic: pick(TUNICS),
          cloak: pick(TUNICS),
          hair: pick(HAIR),
        }, undefined, { bed: { x: -3.0 * side, z: -1.9 } })]
        : []),
      sconce(-1.8 * side, -(roomy ? 4 : 3.5), FACING.south),
    ],
  }
}
