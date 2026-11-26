// @ts-check

import {
  barrel, bench, candle, crate, hearth, person, rug, sconce, shelves, stool, table,
} from '../furniture.js'
import { FACING } from '../window.js'

/**
 * A town's common hall: long tables, a hearth and a corner of stores.
 *
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function hall() {
  return {
    title: 'common hall',
    w: 14,
    d: 10,
    h: 4.6,
    wall: '#cdbf9f',
    floor: '#8a6f4c',
    planks: true,
    items: [
      hearth(0, -4.4),
      rug(0, -1.6, 4, 2.6),
      table(-3.8, -0.5),
      bench(-3.8, -1.4),
      bench(-3.8, 0.4),
      table(3.8, -0.5),
      bench(3.8, -1.4),
      bench(3.8, 0.4),
      barrel(-6.2, -4.2),
      barrel(-5.3, -4.3),
      barrel(-6.2, -3.3),
      crate(6.1, -4.2),
      crate(5.9, -3.2, 0.6),
      candle(-3.8, -0.5),
      candle(3.8, -0.5),
      shelves(6.99, 0.5, FACING.west),
      stool(-1.8, -3.2),
      stool(1.9, -3.1),
      person(1.2, -3.4, 0.4, { tunic: '#7a4a3a', cloak: '#d8c9a3', hair: '#8a8a8a' }),
      person(-5.2, -0.5, 1.6, { tunic: '#4a6a4a', hose: '#3a2a1e', cloak: '#4a6a4a' }),
      sconce(-4.5, -5, FACING.south),
      sconce(4.5, -5, FACING.south),
      sconce(-7, 3.3, FACING.east, false),
      sconce(7, 3.3, FACING.west, false),
    ],
  }
}
