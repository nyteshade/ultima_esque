// @ts-check

import { banner, brazier, person, pillar, rug, sconce, throne } from '../furniture.js'
import { FACING } from '../window.js'

/**
 * The citadel's throne hall: two rows of pillars along a long carpet to a throne.
 *
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function throneHall() {
  const rows = [-6, -2, 2, 6]

  return {
    title: 'throne hall',
    w: 22,
    d: 20,
    h: 8,
    wall: '#c3bdb0',
    floor: '#7b766d',
    items: [
      throne(0, -8.6),
      rug(0, -0.4, 3.4, 15),
      ...rows.flatMap((z) => [pillar(-5, z, 8, 0.5), pillar(5, z, 8, 0.5)]),
      ...rows.flatMap((z, index) => [
        sconce(-11, z + 1.8, FACING.east, index % 2 === 0),
        sconce(11, z + 1.8, FACING.west, index % 2 === 1),
      ]),
      person(0, -8.45, 0, { tunic: '#6a2f3f', cloak: '#b8973e', hair: '#d8d2c0' }, 1.0, {
        trade: 'lord',
      }),
      ...[-6, -1, 4].flatMap((z) => [-1, 1].map((side) =>
        person(side * 2.6, z, -side * Math.PI / 2, {
          tunic: '#6a6f76', hose: '#4a4f56', cloak: '#6a2f3f',
        }, undefined, { trade: 'guard' }))),
      brazier(-2.6, -8.4),
      brazier(2.6, -8.4),
      banner(-6, -9.9),
      banner(6, -9.9),
      banner(-2.4, -9.9, '#b8973e'),
      banner(2.4, -9.9, '#b8973e'),
    ],
  }
}
