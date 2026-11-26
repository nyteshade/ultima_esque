// @ts-check

import { REGIONAL } from '../../interiors/climate.js'
import { building } from '../../interiors/yard-items.js'
import { own } from '/shared/own.mjs'

/**
 * A town as it stands on the world map: four houses around a taller hall. It is a small
 * stand-in for the town you find inside, built from the same kind of houses, so it is
 * built the way the climate it stands in builds: sandstone under flat roofs in dry
 * country, timber in the north, snow on the roofs where it lies.
 *
 * @param {string} [climate] - The climate the town stands in.
 * @returns {import('three').BufferGeometry[]} Painted parts.
 */
export function town(climate = 'temperate') {
  const region = own(REGIONAL, climate)
  const look = (/** @type {number} */ i, /** @type {object} */ local) => (region
    ? {
      to: 'x',
      wall: region.walls[i % region.walls.length],
      roof: region.roofs[i % region.roofs.length],
      timber: region.timber,
      flat: region.flat,
    }
    : { to: 'x', ...local })

  return [
    building(-2.9, -2.4, 3.6, 3.0, 2.9, look(0, {})),
    building(2.9, -2.6, 3.4, 3.2, 2.9, look(1, { roof: '#8a3f2e' })),
    building(-2.8, 2.6, 3.4, 3.0, 2.9, look(2, { wall: '#cdbf9f' })),
    building(2.9, 2.5, 3.6, 2.8, 2.9, look(3, { roof: '#a85a3a' })),
    building(0, 0, 3.2, 3.2, 5.9, look(4, { wall: '#c9c1ab', roof: '#6a2f3f' })),
  ].flatMap((house) => house.parts)
}
