// @ts-check

// The plain rule of the gates that stand at the waystones by night and carry a traveller
// between them: which stones are joined in rings, when a gate is open, where it leads on
// each night of the moon's month, what light it gives and what the HUD says of it.
// `gate-crossing.js` is the rule of stepping through, `gate-travel.js` joins the two frame
// by frame, `gate-light.js` is the light the gates give and `waystone-gate-lights.js`
// draws it. Imported by relative paths, so this file loads under Node and the rule can be
// tested there. `native/rules/src/waystone_gates/` is the same rule in Rust.

import { smoothstep } from '../shared/noise.mjs'
import { nearestWrappedDelta } from '../shared/wrap.mjs'

/** The model of the landmarks that gates stand at. */
export const GATE_MODEL = 'waystone'

/**
 * How high the moon must stand for a gate to begin to open, and to stand fully open, as
 * the height of the unit vector toward it: 0 on the horizon, 1 overhead. A tenth is about
 * six degrees, which the moon climbs in under half an hour of the day.
 */
export const MOON_UP_FROM = 0
export const MOON_UP_FULL = 0.1

/**
 * How low the sun must have sunk for a gate to begin to open, and to stand fully open, as
 * the height of the unit vector toward it: on the horizon, and as far below it as the
 * moon must be above.
 */
export const SUN_DOWN_FROM = 0
export const SUN_DOWN_FULL = -0.1

/**
 * The hours at which the moon rises and sets, 0–24. The daylight rule puts the moon
 * opposite the sun, which rises at 6 and sets at 18; `tests/waystone-gates.test.mjs`
 * holds these to it.
 */
export const MOONRISE_HOUR = 18
export const MOONSET_HOUR = 6

/** Hours in a day. */
const DAY_HOURS = 24

/**
 * The night of the month turns over at midday, half a day after the moon's own day does,
 * so that one night, from dusk through midnight to dawn, is all one night of the month.
 */
const NIGHT_TURNS_AT = 0.5

/**
 * The light of a gate under a new moon and under a full one, as linear red, green and
 * blue: a deep violet that pales to silver as the moon fills.
 */
export const GLOW_NEW_MOON = [0.22, 0.12, 0.62]
export const GLOW_FULL_MOON = [0.78, 0.86, 1]

/**
 * How near a waystone the HUD speaks of its gate, in meters: three tiles, about as far as
 * its oval stands out from the ground round it in the middle zoom's view of eleven tiles.
 * At 14 m a traveller looking straight at a gate a pace and a half off was told nothing.
 */
export const GATE_NOTICED_WITHIN = 30

/**
 * @typedef {object} GateStone
 * @property {number} landmark - The stone's place in the manifest's list of landmarks.
 * @property {string} name - What the stone is called.
 * @property {number} x - Across the map, in tiles.
 * @property {number} y - Down the map, in tiles.
 * @property {number} ring - Which ring the stone belongs to, from 0; -1 for a stone left
 *   over, which has no gate.
 * @property {number} place - Its place in its ring, from 0; -1 for a stone left over.
 */

/**
 * @typedef {object} GateRings
 * @property {GateStone[]} stones - Every waystone, in the order of their numbers.
 * @property {number} ringSize - Stones in a ring: the days of the moon's month.
 * @property {number} ringCount - How many whole rings there are.
 */

/**
 * @param {string} name - A landmark's name, such as "Waystone 12".
 * @returns {number} The number its name ends in, or infinity for a name with none.
 */
function stoneNumber(name) {
  const digits = /(\d+)\s*$/.exec(name)

  return digits ? Number(digits[1]) : Infinity
}

/**
 * Joins the world's waystones in rings, one stone for each night of the moon's month.
 *
 * The stones are taken in the order of the numbers their names end in (those with no
 * number last, and equal numbers in the manifest's order), and each run of `month` of
 * them is a ring. A world whose count of stones is no multiple of the month has stones
 * left over after the last whole ring: they have no gate.
 *
 * @param {{ model: string, name: string, x: number, y: number }[]} landmarks - The
 *   manifest's landmarks.
 * @param {number} month - Days in the moon's month: `LUNAR_DAYS` in `moon.js`. A month
 *   that is not a whole number of one or more makes no rings.
 * @returns {GateRings} The rings.
 */
export function gateRings(landmarks, month) {
  const ringSize = Number.isInteger(month) && month >= 1 ? month : 0
  const found = landmarks
    .map((landmark, index) => ({ landmark, index, number: stoneNumber(landmark.name) }))
    .filter(({ landmark }) => landmark.model === GATE_MODEL)
    .sort((a, b) => (a.number === b.number ? a.index - b.index : a.number < b.number ? -1 : 1))
  const ringCount = ringSize > 0 ? Math.floor(found.length / ringSize) : 0

  return {
    ringSize,
    ringCount,
    stones: found.map(({ landmark, index }, order) => {
      const ringed = order < ringCount * ringSize

      return {
        landmark: index,
        name: landmark.name,
        x: landmark.x,
        y: landmark.y,
        ring: ringed ? Math.floor(order / ringSize) : -1,
        place: ringed ? order % ringSize : -1,
      }
    }),
  }
}

/**
 * Says which night of the moon's month it is.
 *
 * @param {number} moonPhase - Phase of the moon, as the sky draws it: 0 new, 0.5 full,
 *   back to new at 1.
 * @param {number} month - Days in the moon's month.
 * @returns {number} The night, a whole number from 0 up to the month. It turns over at
 *   midday, so the dusk, the midnight and the dawn of one night all give the same. -1
 *   for a phase or a month that names no night: less than none, or not a number.
 */
export function lunarNight(moonPhase, month) {
  const night = Math.floor(moonPhase * month + NIGHT_TURNS_AT) % month

  return night >= 0 ? night : -1
}

/**
 * Says how far open the gates stand. A gate is open only while the moon is above the
 * horizon and the sun below it, and opens and closes over a short while, never at once.
 *
 * @param {number} sunHeight - Height of the unit vector toward the sun, -1 to 1.
 * @param {number} moonHeight - Height of the unit vector toward the moon, -1 to 1.
 * @returns {number} 0 shut, 1 fully open.
 */
export function gateOpenness(sunHeight, moonHeight) {
  return smoothstep(MOON_UP_FROM, MOON_UP_FULL, moonHeight)
    * (1 - smoothstep(SUN_DOWN_FULL, SUN_DOWN_FROM, sunHeight))
}

/**
 * Says where a stone's gate leads on a night of the month.
 *
 * On night `p` every gate of a ring leads to that ring's stone `p`. The gate at stone `p`
 * itself, where the traveller already is, leads across to stone `p` of the next ring, so
 * the rings are joined at the night's stones and every stone can be reached from every
 * other within one month.
 *
 * @param {GateRings} rings - From `gateRings`.
 * @param {number} stone - A stone's place in `rings.stones`.
 * @param {number} night - From `lunarNight`.
 * @returns {number} The place in `rings.stones` of the stone the gate leads to, or -1 for
 *   a stone with no gate tonight: one left over, or the night's stone of a world with
 *   only one ring, which has nowhere further to lead.
 */
export function gateDestination(rings, stone, night) {
  const from = rings.stones[stone]

  if (!from || from.ring < 0 || !(night >= 0 && night < rings.ringSize)) {
    return -1
  }

  if (from.place !== night) {
    return from.ring * rings.ringSize + night
  }

  return rings.ringCount > 1
    ? ((from.ring + 1) % rings.ringCount) * rings.ringSize + night
    : -1
}

/**
 * Says what colour a gate's light is: it follows the moon, deep violet when the moon is
 * new and silver when it is full.
 *
 * @param {number} moonPhase - Phase of the moon: 0 new, 0.5 full, back to new at 1.
 * @returns {number[]} Linear red, green and blue.
 */
export function gateGlow(moonPhase) {
  const lit = 0.5 - 0.5 * Math.cos(moonPhase * Math.PI * 2)

  return GLOW_NEW_MOON.map((dark, channel) => dark + (GLOW_FULL_MOON[channel] - dark) * lit)
}

/**
 * Says what of the sky the gates go by, from the light of the day.
 *
 * @param {{ sun: { y: number }, moon: { y: number }, moonPhase: number }} light - The
 *   daylight: unit vectors toward the sun and the moon, and the moon's phase.
 * @returns {{ sunHeight: number, moonHeight: number, moonPhase: number }} The heights of
 *   those vectors and the phase, as `gateState`, `gateNotice` and `gateLights` take them.
 */
export function gateSky(light) {
  return { sunHeight: light.sun.y, moonHeight: light.moon.y, moonPhase: light.moonPhase }
}

/**
 * Says everything the picture of one gate needs.
 *
 * @param {GateRings} rings - From `gateRings`.
 * @param {number} stone - A stone's place in `rings.stones`.
 * @param {{ sunHeight: number, moonHeight: number, moonPhase: number }} sky - The heights
 *   of the unit vectors toward the sun and the moon, and the moon's phase.
 * @returns {{ open: number, destination: number, glow: number[] }} How far open the gate
 *   stands, 0–1 (always 0 for a stone with no gate tonight); the place in `rings.stones`
 *   of the stone it leads to, or -1; and the colour of its light.
 */
export function gateState(rings, stone, sky) {
  const destination = gateDestination(rings, stone, lunarNight(sky.moonPhase, rings.ringSize))

  return {
    open: destination < 0 ? 0 : gateOpenness(sky.sunHeight, sky.moonHeight),
    destination,
    glow: gateGlow(sky.moonPhase),
  }
}

/**
 * Finds the waystone nearest a place.
 *
 * @param {{ widthTiles: number, heightTiles: number, tileSizeMeters: number }} manifest -
 *   The world manifest.
 * @param {GateRings} rings - From `gateRings`.
 * @param {number} x - Across the map, in tiles. Need not be wrapped.
 * @param {number} y - Down the map, in tiles.
 * @returns {{ stone: number, meters: number }} The stone's place in `rings.stones` and
 *   how far off it is, in meters, the nearest way round the map; -1 and infinity for a
 *   world with no waystones. Of two as near as each other, the first.
 */
export function nearestGate(manifest, rings, x, y) {
  let stone = -1
  let meters = Infinity

  rings.stones.forEach((candidate, index) => {
    const away = Math.hypot(
      nearestWrappedDelta(candidate.x, x, manifest.widthTiles),
      nearestWrappedDelta(candidate.y, y, manifest.heightTiles),
    ) * manifest.tileSizeMeters

    if (away < meters) {
      stone = index
      meters = away
    }
  })

  return { stone, meters }
}

/**
 * Says what the HUD says of the gate at the nearest waystone.
 *
 * @param {GateRings} rings - From `gateRings`.
 * @param {{ stone: number, meters: number }} near - From `nearestGate`.
 * @param {{ sunHeight: number, moonHeight: number, moonPhase: number }} sky - As for
 *   `gateState`.
 * @param {number} hour - The hour of the day, 0–24.
 * @returns {string} Nothing when no waystone is near. Near an open gate, where it leads
 *   tonight; near a shut one, when it next opens; near a stone with no gate, that.
 */
export function gateNotice(rings, near, sky, hour) {
  if (near.stone < 0 || !(near.meters < GATE_NOTICED_WITHIN)) {
    return ''
  }

  if (rings.stones[near.stone].ring < 0) {
    return 'No gate stands at this waystone'
  }

  const night = lunarNight(sky.moonPhase, rings.ringSize)
  const destination = gateDestination(rings, near.stone, night)
  const open = gateOpenness(sky.sunHeight, sky.moonHeight)

  if (open > 0) {
    return destination < 0
      ? 'Every gate leads here tonight; this one is at rest'
      : `The gate leads to ${rings.stones[destination].name} tonight`
  }

  const wait = (((MOONRISE_HOUR - hour) % DAY_HOURS) + DAY_HOURS) % DAY_HOURS
  const hours = Math.ceil(wait)

  return hours <= 1
    ? 'The gate opens at moonrise, within the hour'
    : `The gate opens at moonrise, in ${hours} hours`
}
