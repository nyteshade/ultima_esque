// @ts-check

import {
  createWeather, DRY_SPARES, kindFor, ODDS, PARCHED_FROM, SPELL, TURN, TURN_PACE, turnShare,
  WEATHER,
} from '../../../renderer/weather/weather.js'
import { DOWNWIND } from '../../../renderer/weather/wind.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn picks and of the scripted runs. */
const SEED_PICKS = 1401
const SEED_RUNS = [1402, 1403, 1404, 1405, 1406]

/** The largest double below 1, the most a draw can be. */
const BELOW_ONE = 1 - Number.EPSILON / 2

/** Each of the odds, a hair below it and a hair above. */
const BOUNDARIES = ODDS.flatMap((odd) => [odd - Number.EPSILON / 2, odd, odd + Number.EPSILON])

/**
 * How many frames of the longest step each step of the long run is played for: 2 seconds
 * of weather to a step, so 1500 steps are 50 minutes and about a dozen spells.
 */
const FRAMES_A_STEP = 20

/** Frame lengths, in seconds: none, 120, 60 and 30 a second, the longest step and past it. */
const SHARE_STEPS = [0, 1 / 120, 1 / 60, 1 / 30, 0.1, 0.25, TURN, 1e9]

/**
 * Runs the weather through a script and records it after every step.
 *
 * @param {number} seed - Seed of the script; the weather draws from the seed after it.
 * @param {number} frames - How many steps.
 * @param {number[]} frameLengths - The frame lengths the script mixes, in seconds.
 * @param {number} pressed - How likely a step is to have the next weather asked for.
 * @param {number} [repeat] - How many frames of the same length and dryness each step
 *   is; 1 when left out.
 * @returns {{ args: unknown[], result: unknown }} The weather's seed, how many frames a
 *   step is and the script, each step `[dt, dry, pressed]`, and after each step the name
 *   and the eight measures.
 */
function run(seed, frames, frameLengths, pressed, repeat = 1) {
  const script = mulberry32(seed)
  const weather = createWeather(mulberry32(seed + 1000))
  const steps = []
  const seen = []

  for (let frame = 0; frame < frames; frame++) {
    const dt = frameLengths[Math.floor(script() * frameLengths.length)]
    // Half the time the country gets its rain; otherwise it is as dry as the draw, or
    // exactly as dry as country must be to call rain a dry wind, which is not yet that.
    const dry = script() < 0.5 ? 0 : script() < 0.2 ? PARCHED_FROM : script()
    const next = script() < pressed

    if (next) {
      weather.next()
    }

    let now = weather.update(dt, dry)

    for (let again = 1; again < repeat; again++) {
      now = weather.update(dt, dry)
    }

    steps.push([dt, dry, next])
    seen.push([
      weather.name(), now.cover, now.gray, now.sun, now.ambient, now.visibility, now.fall,
      now.wind, now.storm,
    ])
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([seed + 1000, repeat, steps])),
    result: encodeValue(seen),
  }
}

/**
 * @param {{ result: unknown }[]} runs - Scripted runs.
 * @returns {Map<string, number>} How many recorded frames have each name.
 */
function names(runs) {
  const counts = new Map()

  for (const { result } of runs) {
    for (const [name] of /** @type {string[][]} */ (result)) {
      counts.set(name, (counts.get(name) ?? 0) + 1)
    }
  }

  return counts
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/weather.js',
  tracked: true,
  build() {
    const runs = [
      // Two seconds at a step, so spells run out and the weather changes by itself.
      run(SEED_RUNS[0], 1500, [0.1], 0, FRAMES_A_STEP),
      // Frames of a game, with the next weather asked for now and then, and stopped frames.
      run(SEED_RUNS[1], 900, [1 / 60, 1 / 30, 0.1, 0], 0.03),
      // Long frames: a whole turn in one, a whole spell in one, and far more than that.
      // Each is taken as the longest step, so none of them ends a spell at once.
      run(SEED_RUNS[2], 300, [3, 9, 400, 1e9], 0.1),
      // Frame lengths no clock gives: backward, endless and not a number. Each is a frame
      // of no length, so the weather stands still through it and no measure is lost.
      run(SEED_RUNS[3], 60, [0.1, -1, Infinity, 0.1, 0.1, -Infinity, NaN], 0.2),
      // Quarter seconds only, which add up exactly, so the first spell runs out to exactly
      // nothing in a frame. A quarter second is past the longest step, so each is that.
      run(SEED_RUNS[4], 400, [0.25], 0, FRAMES_A_STEP),
    ]
    const seen = names(runs.slice(0, 2))

    for (const name of [...Object.keys(WEATHER), 'dry wind']) {
      if ((seen.get(`str:${name}`) ?? 0) < 20) {
        throw new Error(`weather: only ${seen.get(`str:${name}`) ?? 0} frames of ${name}`)
      }
    }

    return {
      constants: encodeValue({
        WEATHER, SPELL, TURN, TURN_PACE, ODDS, DRY_SPARES, PARCHED_FROM, DOWNWIND,
      }),
      groups: {
        kindFor: covering('kindFor', table(kindFor, [
          ...[0, BELOW_ONE, ...BOUNDARIES, ...EDGE_NUMBERS].map((pick) => [pick]),
          ...seeded(SEED_PICKS, 200, (random) => [random()]),
        ]), {
          'it clears': [40, (kind) => kind === 0],
          'cloud comes': [30, (kind) => kind === 1],
          'rain comes': [10, (kind) => kind === 2],
          'a storm comes': [5, (kind) => kind === 3],
          'fog comes': [5, (kind) => kind === 4],
        }),
        turnShare: table(turnShare, SHARE_STEPS.map((step) => [step])),
        runs: covering('runs', runs, {
          'every measure is a number after every frame': [5, (frames) =>
            frames.every((/** @type {unknown[]} */ frame) =>
              frame.slice(1).every((measure) => typeof measure === 'number'))],
        }),
      },
    }
  },
}
