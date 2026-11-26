// @ts-check

import * as THREE from 'three'
import { createDaylight } from '../../renderer/daylight.js'

/** Side of the made-up maps the gates are tried on, in tiles, and of a tile, in meters. */
export const GATE_MAP = { widthTiles: 64, heightTiles: 64, tileSizeMeters: 10 }

/**
 * @param {number} count - How many waystones.
 * @returns {any[]} Landmarks: the stones, numbered from 1 and listed backwards, three
 *   tiles apart along a row, with a town among them that is no stone.
 */
const numbered = (count) => [
  ...Array.from({ length: count }, (_, index) => ({
    model: 'waystone', name: `Waystone ${count - index}`, x: (count - index) * 3 + 0.5, y: 4.5,
  })),
  { model: 'town', name: 'Town 3', x: 1.5, y: 1.5 },
]

/**
 * The lists of landmarks the gates are tried on: Meridian's count of stones, two rings of
 * eight; counts that leave stones over, fill one ring, fill none and fill three; none at
 * all; and stones whose names end in no number, in the same number, in a number with
 * noughts before it and in spaces, which settle the order they are taken in.
 */
export const GATE_WORLDS = [
  numbered(16), numbered(19), numbered(8), numbered(5), numbered(24), [],
  [
    { model: 'waystone', name: 'The Old Stone', x: 60.5, y: 60.5 },
    { model: 'waystone', name: 'Waystone 2', x: 0.5, y: 0.5 },
    { model: 'waystone', name: 'Stone 4 of the north', x: 63.5, y: 0.5 },
    { model: 'waystone', name: 'Marker 2', x: 30.5, y: 62.5 },
    { model: 'keep', name: 'Waystone 1', x: 9.5, y: 9.5 },
    { model: 'waystone', name: 'Waystone 007 ', x: 31.5, y: 31.5 },
    { model: 'waystone', name: 'Waystone 10', x: 20.5, y: 40.5 },
    { model: 'waystone', name: '3', x: 40.5, y: 20.5 },
    { model: 'waystone', name: '', x: 50.5, y: 10.5 },
    { model: 'waystone', name: 'Waystone 1', x: 10.5, y: 50.5 },
  ],
]

/**
 * Says where the sun and the moon stand and what the moon's phase is, as the daylight
 * rule has it.
 *
 * @param {number} hour - The hour of the day, 0–24.
 * @param {number} days - Midnights since the daylight's first morning.
 * @returns {number[]} `[sunHeight, moonHeight, moonPhase]`: the heights of the unit
 *   vectors toward the sun and the moon, and the phase.
 */
export function skyAt(hour, days) {
  const daylight = createDaylight(new THREE.Vector3())
  // The daylight starts at 10 in the morning.
  const since = 24 * days + hour - 10

  daylight.skip(since < 0 ? since + 24 : since)

  const light = daylight.update(0)

  return [light.sun.y, light.moon.y, light.moonPhase]
}

/**
 * Hours through a day: the middle of the day and of the night, and closely through the
 * half hours either side of moonrise and moonset, where the gates open and shut.
 */
export const GATE_HOURS = [
  0, 3, 5, 5.5, 5.6, 5.7, 5.8, 5.9, 5.95, 5.99, 6, 6.01, 6.2, 9, 12, 12.01, 15, 17.5, 17.8,
  17.99, 18, 18.01, 18.05, 18.1, 18.2, 18.3, 18.4, 18.5, 18.6, 19, 21, 23.99,
]
