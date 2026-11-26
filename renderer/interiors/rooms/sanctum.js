// @ts-check

import { altar, candle, person, pillar, rug, sconce } from '../furniture.js'
import { FACING } from '../window.js'

/**
 * A shrine's sanctum: an altar with a glowing crystal inside a ring of pillars.
 *
 * @returns {import('../interior.js').RoomPlan} The room plan.
 */
export function sanctum() {
  // Six pillars, the first due east of the altar, so that the ring opens toward the door:
  // the two nearest it stand either side of the rug, and the way from the door to the
  // altar is clear. Turned half a step, one would stand on the rug where a visitor enters.
  const ring = Array.from({ length: 6 }, (_, i) => {
    const turn = i / 6 * Math.PI * 2

    return pillar(Math.cos(turn) * 3.6, Math.sin(turn) * 3.6 - 0.6, 5.5, 0.3)
  })

  return {
    title: 'sanctum',
    w: 11,
    d: 11,
    h: 5.5,
    wall: '#d9d6cc',
    floor: '#bdb9ad',
    items: [
      altar(0, -0.6),
      rug(0, 3.1, 2.2, 3.6, '#3f6f7a'),
      ...ring,
      candle(-0.6, -0.6, 1.0),
      candle(0.6, -0.6, 1.0),
      person(1.6, 0.6, -0.6, { tunic: '#e6dfcf', cloak: '#e6dfcf', hose: '#8a8378', hair: '#8a8a8a' }, undefined, { trade: 'keeper' }),
      sconce(-3, -5.5, FACING.south),
      sconce(3, -5.5, FACING.south),
      sconce(-5.5, 2, FACING.east, false),
      sconce(5.5, 2, FACING.west, false),
    ],
  }
}
