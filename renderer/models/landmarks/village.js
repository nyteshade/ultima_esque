// @ts-check

import { REGIONAL } from '../../interiors/climate.js'
import { building } from '../../interiors/yard-items.js'
import { own } from '/shared/own.mjs'

/**
 * A village as it stands on the world map: three cottages, thatched in temperate
 * country and otherwise built the way the climate around them builds.
 *
 * @param {string} [climate] - The climate the village stands in.
 * @returns {import('three').BufferGeometry[]} Painted parts.
 */
export function village(climate = 'temperate') {
  const region = own(REGIONAL, climate)
  const look = region
    ? {
      to: 'x', wall: region.walls[0], roof: region.roofs[0], timber: region.timber, flat: region.flat,
    }
    : { to: 'x', wall: '#c8b996', roof: '#b89a52' }

  return [
    building(-2.4, -1.4, 3.4, 2.9, 2.9, look),
    building(2.3, -0.8, 3.2, 3.0, 2.9, look),
    building(0.2, 2.6, 3.4, 2.8, 2.9, look),
  ].flatMap((house) => house.parts)
}
