// @ts-check

import { mulberry32 } from '/shared/rng.mjs'
import {
  barrel, bench, candle, counter, hearth, person, rug, sconce, shelves, stool, table,
  tableware,
} from '../furniture.js'
import { FACING } from '../window.js'

const COATS = ['#7a4a3a', '#4a6a4a', '#5a4a7a', '#3f5f7a', '#8a7a4a', '#6a6a6a']

/**
 * An inn's taproom: a counter with casks behind it, a fire, and tables where a few of
 * the town sit over their drink. It is nearly empty by day, fills up in the evening and
 * empties again after midnight.
 *
 * @param {number} [seed] - The inn's seed.
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function inn(seed = 1) {
  const rng = mulberry32(seed)
  const pick = (/** @type {string[]} */ list) => list[Math.floor(rng() * list.length)]
  const seats = [
    [-4.0, 0.4, 0], [-2.8, 2.2, Math.PI], [3.9, 3.1, Math.PI], [4.9, 1.3, 0], [3.4, -2.2, 2.72],
  ]
  // One or two sit here all day. The rest come in when work is done and go home to bed.
  const patrons = seats.map(([x, z, turn], index) =>
    person(x, z, turn, {
      tunic: pick(COATS),
      cloak: pick(COATS),
      hat: /** @type {any} */ (pick(['cap', 'hood', '', ''])) || undefined,
      girth: 0.9 + 0.3 * rng(),
    }, 0.52, { hours: index === Math.floor(seed) % seats.length ? [9, 1] : [16 + rng() * 3, 0.5] }))

  return {
    title: 'inn',
    w: 14,
    d: 11,
    h: 4.2,
    wall: '#c8b996',
    floor: '#7d6a4c',
    planks: true,
    items: [
      counter(-2.5, -3.3, 5.5),
      barrel(-5.9, -4.8),
      barrel(-4.9, -4.9),
      barrel(-3.9, -4.8),
      shelves(-1.6, -5.49, FACING.south),
      person(-2.4, -4.3, 0, { tunic: '#d8c9a3', cloak: '#7a4a3a', hair: '#4a3324', girth: 1.2 }, undefined, { trade: 'innkeeper' }),
      hearth(4.6, -4.9),
      rug(4.6, -2.6, 3.4, 2),
      stool(3.4, -2.2),
      stool(5.8, -2.4),
      table(-3.4, 1.3, 2.6, 1.1),
      bench(-3.4, 0.4, 2.4),
      bench(-3.4, 2.2, 2.4),
      table(4.4, 2.2, 2.2, 1.1),
      bench(4.4, 1.3, 2),
      bench(4.4, 3.1, 2),
      candle(-3.4, 1.3),
      candle(4.4, 2.2),
      // A place is laid wherever someone may sit, whether or not they are in tonight.
      tableware(-4.0, 1.0, true),
      tableware(-2.8, 1.6),
      tableware(3.9, 2.5, true),
      tableware(4.9, 1.9),
      ...patrons,
      sconce(-6.2, -5.5, FACING.south),
      sconce(1.4, -5.5, FACING.south),
      sconce(-7, 2.5, FACING.east, false),
      sconce(7, 2.5, FACING.west, false),
    ],
  }
}
