// @ts-check

import * as THREE from 'three'
import { createDaylight } from '../../../renderer/daylight.js'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn steps and skips, and how many of each are drawn. */
const SEED_STEPS = 871
const SEED_SKIPS = 872
const DRAWN = 120

/** Hours in a day. */
const DAY = 24

/** A drawn frame lasts up to this long, in seconds: the longest step and well past it. */
const LONGEST_FRAME = 0.25

/**
 * Hours to skip before the step that is measured, which land the clock just short of
 * midnight, where a step carries it into the next day, and on midnight itself.
 */
const NEAR_MIDNIGHT = [13.99, 13.999999, 14 - 1e-12, 13.5, 14]

/**
 * Steps of the clock, in seconds: none, one frame at 120 and at 60 a second, the longest
 * step, and those past it that are taken as the longest step (a second, a game hour, a
 * whole day and more); then the lengths no clock gives, each a frame of no length.
 */
const STEPS = [
  0, 1 / 120, 1 / 60, 0.1, 1, 60, 1439.999, 1440, 2880, 36, 0.6, -1, NaN, Infinity, -Infinity,
]

/** Hours to skip: none, half an hour, into the next day, whole days and nearly two. */
const SKIPS = [0, 0.5, 14, 24, 47.5, 48]

/**
 * Sets a fresh clock on by some hours, then calls a function on it and reads the clock
 * before and after.
 *
 * @param {number} skip - Hours to set the clock on from its start, 0 or more.
 * @param {(daylight: ReturnType<typeof createDaylight>) =>
 *   import('../../../renderer/daylight.js').Daylight} act - What to do to it. It hands
 *   back the light, which carries the clock.
 * @returns {{ before: [number, number], after: [number, number] }} The hour and the days
 *   passed, before and after.
 */
function clockAround(skip, act) {
  const daylight = createDaylight(new THREE.Vector3())

  daylight.skip(skip)

  const start = daylight.update(0)
  /** @type {[number, number]} */
  const before = [start.hour, start.days]
  // Read from what the call itself hands back: another `update` to look at the clock
  // would carry a clock left past midnight over once more.
  const end = act(daylight)

  return { before, after: [end.hour, end.days] }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/daylight.js',
  tracked: true,
  build() {
    const steps = [
      ...[0, ...NEAR_MIDNIGHT].flatMap((skip) => STEPS.map((dt) => [skip, dt])),
      ...seeded(SEED_STEPS, DRAWN, (random) =>
        [between(random, 0, DAY * 3), between(random, 0, LONGEST_FRAME)]),
    ]
    const skips = [
      ...[0, ...NEAR_MIDNIGHT].flatMap((skip) => SKIPS.map((on) => [skip, on])),
      ...seeded(SEED_SKIPS, DRAWN, (random) =>
        [between(random, 0, DAY * 3), between(random, 0, DAY * 4)]),
    ]
    /** @type {Map<string, [number, number]>} */
    const advanced = new Map()
    /** @type {Map<string, [number, number]>} */
    const skipped = new Map()
    /** @type {number[][]} */
    const advanceInputs = []
    /** @type {number[][]} */
    const skipInputs = []

    for (const [skip, dt] of /** @type {number[][]} */ (steps)) {
      const { before, after } = clockAround(skip, (daylight) => daylight.update(dt))

      advanced.set(`${before} ${dt}`, after)
      advanceInputs.push([...before, dt])
    }

    for (const [skip, on] of /** @type {number[][]} */ (skips)) {
      const { before, after } = clockAround(skip, (daylight) => {
        daylight.skip(on)

        return daylight.update(0)
      })

      skipped.set(`${before} ${on}`, after)
      skipInputs.push([...before, on])
    }

    return {
      groups: {
        advance: table((hour, days, dt) => advanced.get(`${hour},${days} ${dt}`), advanceInputs),
        skip: table((hour, days, on) => skipped.get(`${hour},${days} ${on}`), skipInputs),
      },
    }
  },
}
