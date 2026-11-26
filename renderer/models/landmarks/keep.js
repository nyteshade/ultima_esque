// @ts-check

import { building } from '../../interiors/yard-items.js'
import { pennant, tower, wall } from './parts.js'

/**
 * A keep as it stands on the world map: a tall stone hall with windows, inside a square
 * of curtain wall with a tower on each corner.
 *
 * @returns {import('three').BufferGeometry[]} Painted parts.
 */
export function keep() {
  const corners = [[-3.4, -3.4], [3.4, -3.4], [-3.4, 3.4], [3.4, 3.4]]

  return [
    ...building(0, -0.4, 4.4, 4.2, 8.8, { to: 'x', wall: '#b3aea2', roof: '#4f5d7a' }).parts,
    wall({ x: 0, z: -3.4, w: 6.8, h: 4.2, d: 0.6 }),
    wall({ x: -3.4, z: 0, w: 0.6, h: 4.2, d: 6.8 }),
    wall({ x: 3.4, z: 0, w: 0.6, h: 4.2, d: 6.8 }),
    wall({ x: -2.2, z: 3.4, w: 2.4, h: 4.2, d: 0.6 }),
    wall({ x: 2.2, z: 3.4, w: 2.4, h: 4.2, d: 0.6 }),
    ...corners.flatMap(([x, z]) => tower({ x, z, r: 1.0, h: 6.4 })),
    ...pennant({ x: 0, y: 10.6, z: -0.4, color: '#2f4f6a' }),
  ]
}
