// @ts-check

import {
  createBreathPuffs, PUFF_COLOR, PUFF_COUNT, PUFF_LIFE, PUFF_OPACITY, PUFF_ROUGHNESS, puffRadius,
} from '../../../renderer/breath-puffs.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn shares of a life and for each scripted walk. */
const SEED_RADIUS = 1401
const SEED_WALKS = [1402, 1403, 1404, 1405]

/** Frames in each scripted walk, and how often what shows is recorded, to keep the file small. */
const FRAMES = 480
const RECORD_EVERY = 4

/** Frame lengths a walk mixes, in seconds: the usual ones and none at all. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0]

/**
 * Now and then a frame is a stall: longer than a puff slows in (its speed turns round)
 * or longer than a puff lives. `STALL_CHANCE` is the chance of one each frame.
 */
const STALLS = [0.7, 2.5]
const STALL_CHANCE = 0.02

/**
 * How far the made-up map runs before it repeats, east and south, in meters. A puff of
 * breath goes no further than a meter, so a small map keeps every walk crossing its
 * seams; the walks are handed over wrapped.
 */
const MAP = Object.freeze({ width: 64, depth: 48 })

/** How much of its life a puff has had: the ends, between, and what the rule never asks. */
const DONE = [0, -0, 0.001, 0.25, 0.5, 0.75, 0.9999999999999999, 1, 1.5, -0.5, NaN, Infinity]

/**
 * Frames no walk of the game holds: a place, a heading, an effort or a frame length that
 * is not a number or is endless. `[dt, x, y, z, turn, cold, effort]` each.
 */
const ODD_FRAMES = [
  [0.4, 1, 2, 3, 0.5, true, 1], [0.4, 1, 2, 3, 0.5, true, 1], [0.4, 1, 2, 3, 0.5, true, 1],
  [1, NaN, 2, 3, 0.5, true, 1], [1, 1, Infinity, 3, 0.5, true, 1],
  [1, -0, -0, -0, NaN, true, 1], [1, 1, 2, 3, Infinity, true, 1],
  [1, 1e6 + 0.3, -1e6, 3, -7.5, true, Infinity], [1, 1, 2, 3, 0.5, true, -3],
  [0.1, 1, 2, 3, 0.5, false, 0], [Infinity, 1, 2, 3, 0.5, true, 0.5],
  [0.1, 1, 2, 3, 0.5, true, 0.5], [NaN, 1, 2, 3, 0.5, true, 0.5],
  [0.1, 1, 2, 3, 0.5, true, 0.5], [3, 1, 2, 3, 0.5, true, 1],
]

/**
 * Plays frames to the puffs and records every puff after one frame in `every`.
 *
 * @param {unknown[][]} frames - `[dt, x, y, z, turn, cold, effort]` for each frame.
 * @param {number} every - Records what shows after one frame in this many.
 * @returns {{ args: unknown[], result: unknown, breaths: number, gone: number }} The
 *   frames and, after each recorded one, every puff as `[x, y, z, radius]`; and how
 *   many puffs were breathed out and how many thinned right away over the whole of it.
 */
function play(frames, every) {
  const puffs = createBreathPuffs(MAP)
  const shown = []
  let before = Array.from({ length: PUFF_COUNT }, () => 0)
  let breaths = 0
  let gone = 0

  frames.forEach((frame, at) => {
    const [dt, x, y, z, turn, cold, effort] = /** @type {any[]} */ (frame)
    const now = puffs(dt, x, y, z, turn, cold, effort).map((puff) =>
      [puff.x, puff.y, puff.z, puff.radius])

    breaths += now.filter((puff, index) => puff[3] > 0 && before[index] === 0).length
    gone += now.filter((puff, index) => puff[3] === 0 && before[index] > 0).length
    before = now.map((puff) => puff[3])

    if (at % every === 0) {
      shown.push(now)
    }
  })

  return {
    args: /** @type {unknown[]} */ (encodeValue([frames, every, [MAP.width, MAP.depth]])),
    result: encodeValue(shown),
    breaths,
    gone,
  }
}

/**
 * Scripts a walk: the head drifts and turns, and now and then the air warms or cools.
 *
 * @param {number} seed - Seed of the script.
 * @param {number} effort - How hard the walker works at most, 0–1.
 * @param {number} warmSpells - The chance each frame that the cold comes or goes.
 * @returns {unknown[][]} `[dt, x, y, z, turn, cold, effort]` for each frame.
 */
function walk(seed, effort, warmSpells) {
  const random = mulberry32(seed)
  let cold = true
  let x = between(random, -300, 300)
  let z = between(random, -300, 300)
  let turn = between(random, -4, 4)

  return Array.from({ length: FRAMES }, () => {
    const dt = random() < STALL_CHANCE
      ? STALLS[Math.floor(random() * STALLS.length)]
      : FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

    cold = random() < warmSpells ? !cold : cold
    turn += between(random, -0.2, 0.2)
    x += Math.sin(turn) * dt * 3
    z += Math.cos(turn) * dt * 3

    return [
      dt, wrapCoord(x, MAP.width), between(random, 1.2, 1.8), wrapCoord(z, MAP.depth), turn,
      cold, random() * effort,
    ]
  })
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/breath-puffs.js',
  tracked: true,
  build() {
    const walks = [
      play(walk(SEED_WALKS[0], 0, 0), RECORD_EVERY),
      play(walk(SEED_WALKS[1], 1, 0), RECORD_EVERY),
      play(walk(SEED_WALKS[2], 1, 0.02), RECORD_EVERY),
      play(walk(SEED_WALKS[3], 0.4, 0.1), RECORD_EVERY),
    ]

    // A walk that breathes out more puffs than there are has had a new puff take the
    // place of the oldest, and one that thins away has lived its whole life.
    for (const [at, { breaths, gone }] of walks.entries()) {
      if (breaths < (at === 1 ? PUFF_COUNT + 2 : 4) || gone < 3) {
        throw new Error(`breath: walk ${at} breathes ${breaths} puffs and ${gone} thin away`)
      }
    }

    return {
      constants: encodeValue({ PUFF_COUNT, PUFF_LIFE, PUFF_COLOR, PUFF_ROUGHNESS, PUFF_OPACITY }),
      groups: {
        puffRadius: table(puffRadius, [
          ...DONE.map((done) => [done]),
          ...seeded(SEED_RADIUS, 60, (random) => [random()]),
        ]),
        breaths: walks.map(({ args, result }) => ({ args, result })),
        oddBreaths: [play(ODD_FRAMES, 1)].map(({ args, result }) => ({ args, result })),
      },
    }
  },
}
