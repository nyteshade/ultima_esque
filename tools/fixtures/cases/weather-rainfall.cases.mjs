// @ts-check

import {
  createRainfall, DROP_COUNT, DROP_SEED, dropCount, DUST_SHOWS_FROM, FALL_BELOW_EYE,
  FALL_HEIGHT, FALL_KINDS, FALL_REACH, FULL_SIZE_FROM, SHOWN_STRIDE, STREAK_LEAN, streakLean,
  whatFalls, WIND_SLANT,
} from '../../../renderer/weather/rainfall.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn inputs and of the scripted runs. */
const SEED_FALLS = 1441
const SEED_LEANS = 1442
const SEED_RUNS = [1443, 1444, 1445]

/** One drop in this many is recorded each frame, and the first and last showing as well. */
const RECORD_EVERY = 131

/** Shares from 0 to 1, with the edge at which dust shows and what is not a number. */
const SHARES = [0, DUST_SHOWS_FROM, DUST_SHOWS_FROM + 1e-12, 0.5, 1, NaN]

/** The kinds, in the order a script's number picks them. */
const KINDS = /** @type {(keyof typeof FALL_KINDS)[]} */ (Object.keys(FALL_KINDS))

/**
 * Runs the rain through a script and records some of the drops after each frame.
 *
 * @param {number} seed - Seed of the script.
 * @param {number} frames - How many frames.
 * @param {number[]} frameLengths - The frame lengths the script mixes, in seconds.
 * @param {number} far - How far from the middle of the world the eye roams, in meters.
 * @returns {{ args: unknown[], result: unknown }} The script, each step `[dt, x, y, z,
 *   kind, amount, wind]`, with how often a drop is recorded; and for each frame how many
 *   drops show and the recorded ones as `[index, x, y, z, size]`.
 */
function run(seed, frames, frameLengths, far) {
  const script = mulberry32(seed)
  const rain = createRainfall()
  const steps = []
  const seen = []
  let kind = 0

  for (let frame = 0; frame < frames; frame++) {
    const dt = frameLengths[Math.floor(script() * frameLengths.length)]

    // The kind changes now and then; the amount and the wind come and go.
    if (script() < 0.1) {
      kind = Math.floor(script() * KINDS.length)
    }

    const amount = script() < 0.15 ? 0 : between(script, -0.1, 1.2)
    const step = [
      dt, between(script, -far, far), between(script, 0, 80), between(script, -far, far), kind,
      amount, script(),
    ]
    const count = rain.update(dt, step[1], step[2], step[3], KINDS[kind], amount, step[6])
    const drops = []

    for (let drop = 0; drop < count; drop++) {
      if (drop % RECORD_EVERY === 0 || drop === count - 1) {
        drops.push([drop, ...rain.shown.subarray(drop * SHOWN_STRIDE, (drop + 1) * SHOWN_STRIDE)])
      }
    }

    steps.push(step)
    seen.push([count, drops])
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([steps, RECORD_EVERY])),
    result: encodeValue(seen),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/rainfall.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        DROP_COUNT, DROP_SEED, DUST_SHOWS_FROM, FALL_BELOW_EYE, FALL_HEIGHT, FALL_KINDS,
        FALL_REACH, FULL_SIZE_FROM, STREAK_LEAN, WIND_SLANT,
      }),
      groups: {
        whatFalls: covering('whatFalls', table(whatFalls, [
          ...cross(SHARES, SHARES, [false, true], [false, true]),
          ...seeded(SEED_FALLS, 120, (random) =>
            [random(), random() < 0.5 ? 0 : random() * 0.1, random() < 0.3, random() < 0.3]),
        ]), {
          'rain falls': [20, (falls) => falls.kind === 'str:rain' && falls.amount > 0],
          'snow falls': [20, (falls) => falls.kind === 'str:snow' && falls.amount > 0],
          'dust blows': [20, (falls) => falls.kind === 'str:dust' && falls.amount > 0],
          'the sky is out of sight': [40, (falls, [, , , hidden]) => hidden && falls.amount === 0],
        }),
        dropCount: table(dropCount, [
          ...EDGE_NUMBERS, 0.0001, 0.00019, 0.0002, 0.5 / DROP_COUNT, 1.5 / DROP_COUNT, 0.3, 0.7,
          1 - 0.5 / DROP_COUNT, 0.9999,
        ].map((amount) => [amount])),
        streakLean: table(streakLean, [
          ...cross([0, -0, 1.2, -1.2, Math.PI / 2, Math.PI, 7, NaN, Infinity], [0, 0.55, 1, NaN]),
          ...seeded(SEED_LEANS, 100, (random) => [between(random, -4, 4), random()]),
        ]),
        // Where every drop is before the first frame.
        offsets: table(() => createRainfall().offsets, [[]]),
        runs: [
          // Frames of a game, standing about.
          run(SEED_RUNS[0], 90, [1 / 120, 1 / 60, 1 / 30, 0], 30),
          // Far from the middle of the world on both sides of zero, and long frames, each
          // taken as the longest step.
          run(SEED_RUNS[1], 60, [0.1, 1, 30], 1e5),
          // Frame lengths no clock gives: backward, endless and not a number. Each is a
          // frame of no length, in which no drop moves.
          run(SEED_RUNS[2], 12, [1 / 60, -1 / 60, 1 / 60, Infinity, NaN], 30),
        ],
      },
    }
  },
}
