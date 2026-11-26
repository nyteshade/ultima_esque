// @ts-check

import {
  banner, bench, brazier, candle, person, pillar, rug, sconce, table, throne,
} from '../furniture.js'
import { FACING } from '../window.js'

/**
 * A keep's great hall: a pillared room with a high table and a lord's seat.
 *
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function greatHall() {
  return {
    title: 'great hall',
    w: 18,
    d: 13,
    h: 6,
    wall: '#a9a59b',
    floor: '#6f6a62',
    items: [
      throne(0, -5.3, '#2f4f6a'),
      rug(0, -0.5, 3, 9, '#2f4f6a'),
      ...[-5.5, 5.5].flatMap((x) => [-3.5, 0.5, 4].map((z) => pillar(x, z, 6))),
      table(-2.9, -1.5, 1.2, 4.5),
      bench(-3.9, -1.5, 0.5),
      table(2.9, -1.5, 1.2, 4.5),
      bench(3.9, -1.5, 0.5),
      candle(-2.9, -2.6),
      candle(-2.9, -0.4),
      candle(2.9, -2.6),
      candle(2.9, -0.4),
      person(0, -5.15, 0, { tunic: '#2f4f6a', cloak: '#b8973e', hair: '#4a3324' }, 1.0, { trade: 'lord' }),
      person(-1.9, 4.6, 0, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#2f4f6a' }, undefined, { trade: 'guard' }),
      person(1.9, 4.6, 0, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#2f4f6a' }, undefined, { trade: 'guard' }),
      brazier(-1.8, -5.6),
      brazier(1.8, -5.6),
      ...[-4.4, 0.4, 4.9].flatMap((z, index) => [
        sconce(-9, z, FACING.east, index !== 1),
        sconce(9, z, FACING.west, index === 1),
      ]),
      banner(-3.5, -6.4, '#2f4f6a'),
      banner(3.5, -6.4, '#2f4f6a'),
    ],
  }
}
