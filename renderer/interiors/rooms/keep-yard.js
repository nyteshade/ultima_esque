// @ts-check

import { person } from '../furniture.js'
import { building, haystack, lamp, paving, tree, well } from '../yard-items.js'

/**
 * A keep's bailey: the great hall at the back, barracks and stables down the sides.
 *
 * @returns {import('../interior.js').RoomPlan} The plan.
 */
export function keepYard() {
  const stone = '#a9a59b'

  return {
    title: 'bailey',
    outdoor: true,
    w: 66,
    d: 58,
    h: 8,
    wall: stone,
    floor: '#7f8a5c',
    items: [
      paving(0, 6, 7, 42),
      building(0, -19, 26, 14, 9, { to: 'great-hall', label: 'great hall', wall: '#b3aea2', roof: '#4f5d7a' }),
      building(-23, 2, 12, 16, 4.5, { to: 'barracks', label: 'barracks', wall: stone, roof: '#5d4630' }),
      building(23, 4, 12, 12, 4, { label: 'stables', wall: '#8a6a42', roof: '#5d4630', timber: true }),
      building(23, -14, 10, 9, 4, { to: 'cottage', label: 'steward\'s house', wall: stone }),
      well(-10, 14),
      lamp(-5, 20),
      lamp(5, 20),
      lamp(-5, -8),
      lamp(5, -8),
      person(-4.4, 26, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#2f4f6a' }, undefined, { trade: 'guard' }),
      person(4.4, 26, Math.PI, { tunic: '#6a6f76', hose: '#4a4f56', cloak: '#2f4f6a' }, undefined, { trade: 'guard' }),
      haystack(24, 16),
      haystack(27, 19),
      tree(12, 18, 6),
    ],
  }
}
