// @ts-check

import * as THREE from 'three'
import { createDaylight } from '../../../renderer/daylight.js'
import { LUNAR_DAYS } from '../../../renderer/moon.js'
import { covering } from '../coverage.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn skips, and how many are drawn. */
const SEED_SKIPS = 861
const DRAWN = 200

/** The clock starts at this hour, in daylight.js. A skip of 0 leaves it there. */
const START_HOUR = 10

/** Hours in a day. */
const DAY = 24

/** The day is swept in steps of this, in hours: a quarter of an hour. */
const STEP = 0.25

/** Drawn skips reach this many hours on: two turns of the moon and a little. */
const REACH = 17 * DAY

/**
 * Hours to skip that land the clock on the turns of the day. From a start at 10: the
 * hour the light changes from moon to sun and back (the sun's height is -0.04 at about
 * 05:51 and 18:09), sunrise and sunset to the last place either side, noon, midnight,
 * and a whole turn of the moon on.
 */
const TURNS = [
  19.847, 19.848, 8.152, 8.153, 20, 19.999999999999996, 20.000000000000004, 8,
  7.999999999999999, 2, 14, 13.999999999999998, LUNAR_DAYS * DAY, LUNAR_DAYS * DAY / 2,
]

/** @param {THREE.Vector3} vector @returns {number[]} Its three parts. */
const xyz = (vector) => [vector.x, vector.y, vector.z]

/** @param {THREE.Color} color @returns {number[]} Its three channels, in linear light. */
const rgb = (color) => [color.r, color.g, color.b]

/**
 * Runs a fresh clock on by some hours and reads the light. The clock keeps its own hour
 * and day, so they are read back and recorded: they are what the port is given.
 *
 * @param {number} skip - Hours to run the clock on from its start, 0 or more.
 * @returns {{ hour: number, days: number, light: object }} When it is and the light then.
 */
function lightAfter(skip) {
  const lightDirection = new THREE.Vector3()
  const daylight = createDaylight(lightDirection)

  daylight.skip(skip)

  const state = daylight.update(0)

  return {
    hour: state.hour,
    days: state.days,
    light: {
      moonPhase: state.moonPhase,
      day: state.day,
      dusk: state.dusk,
      sun: xyz(state.sun),
      moon: xyz(state.moon),
      lightDirection: xyz(lightDirection),
      lightColor: rgb(state.lightColor),
      lightLevel: state.lightLevel,
      ambient: state.ambient,
      horizon: rgb(state.horizon),
    },
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/daylight.js',
  tracked: true,
  build() {
    const skips = [
      ...Array.from({ length: DAY / STEP }, (_, index) => index * STEP),
      ...TURNS,
      ...seeded(SEED_SKIPS, DRAWN, (random) => [between(random, 0, REACH)]).flat(),
    ]
    const moments = /** @type {number[]} */ (skips).map(lightAfter)
    const answers = new Map(
      moments.map((moment) => [`${moment.hour} ${moment.days}`, moment.light]),
    )

    return {
      constants: { START_HOUR, LUNAR_DAYS },
      groups: {
        daylight: covering('daylight', table(
          (hour, days) => answers.get(`${hour} ${days}`),
          moments.map((moment) => [moment.hour, moment.days]),
        ), {
          'the sun lights the world': [120, (light) => light.lightLevel > 0 && light.day > 0.5],
          'the moon lights the world': [60, (light) => light.lightColor[2] > light.lightColor[0]],
          'the horizon glows': [30, (light) => light.dusk > 0],
          'the light is lifted off the horizon': [20, (light) =>
            light.lightDirection[1] > 0 && light.sun[1] < 0.06 && light.moon[1] < 0.2],
        }),
      },
    }
  },
}
