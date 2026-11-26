// @ts-check

import { mulberry32 } from '/shared/rng.mjs'
import {
  bed, bench, brazier, candle, crate, person, rack, sconce, table,
} from '../furniture.js'
import { FACING } from '../window.js'

/**
 * A barracks: two rows of cots with a chest at the foot of each, spears racked on the end
 * wall, and a table where whoever is off watch sits.
 *
 * @param {number} [seed] - The barracks' seed.
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function barracks(seed = 1) {
  const rng = mulberry32(seed)
  const livery = { tunic: '#6a6f76', hose: '#4a4f56', cloak: rng() < 0.5 ? '#2f4f6a' : '#6a2f3f' }
  const cots = [-5.6, 5.6].flatMap((x) => [-2.6, 0, 2.6].flatMap((z) => [
    bed(x, z, '#5a5f66'),
    crate(x + (x < 0 ? 1.5 : -1.5), z + 0.9, 0.55),
  ]))

  return {
    title: 'barracks',
    w: 15,
    d: 10,
    h: 4.2,
    wall: '#b3aea2',
    floor: '#6f6557',
    items: [
      ...cots,
      rack(-2.2, -4.99),
      rack(2.2, -4.99),
      brazier(0, -3.4),
      table(0, 0.6, 2.4, 1.1),
      bench(0, -0.3, 2.2),
      bench(0, 1.5, 2.2),
      candle(0, 0.6),
      // The day watch, off duty. At night they are in their cots. This one stands at the
      // end of the near bench, clear of the way in from the door.
      person(1.9, 2.2, Math.PI, livery, undefined, { trade: 'guard', bed: { x: -5.6, z: 0 } }),
      ...(rng() < 0.6
        ? [person(-0.6, -1.1, 0.2, livery, undefined, {
          trade: 'guard', bed: { x: 5.6, z: -2.6 },
        })]
        : []),
      sconce(-5, -5, FACING.south),
      sconce(5, -5, FACING.south),
    ],
  }
}
