// @ts-check

import {
  BUBBLE_COLOR, BUBBLE_COUNT, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, createBubbleStream,
} from '../../../renderer/bubble-stream.js'
import { createSea } from '../../../renderer/sea.js'
import { SWELL_MOST } from '../../../renderer/water-surface.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'

/** Seeds of the scripted dives: each seeds both the script and the stream's own draws. */
const SEEDS = [981, 982, 983]
const SEED_AT_THE_SURFACE = 984
const SEED_LONG = 985
const SEED_EVERY_BUBBLE = 986

/** Frames in each scripted dive, and the frame lengths it mixes, in seconds. */
const FRAMES = 600
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 30, 0]

/**
 * Frame lengths of the long dive, in seconds: long enough that in `FRAMES` frames more
 * bubbles are breathed out than the stream holds, so it comes round to its first again.
 */
const LONG_FRAME_LENGTHS = [1 / 30, 0.05, 0.1]

/** Frames of the dive in which every bubble is recorded, those still waiting as well. */
const EVERY_BUBBLE_FRAMES = 40

/**
 * How far under the surface a bubble is gone: the `0.05` in bubble-stream.js. A diver
 * whose mouth is exactly this deep breathes out bubbles that are gone at once.
 */
const GONE_BELOW_SURFACE = 0.05

/** Height of mean sea level in the scripts, in meters. */
const SURFACE = 0

/**
 * The map the scripted dives are under, as a manifest gives it: the made-up walking
 * world's 24 tiles of 10 m each way. The dives keep within its open sea.
 */
const MAP = Object.freeze({ widthTiles: 24, heightTiles: 24, tileSizeMeters: 10 })

/**
 * The tide of the scripted dives, in meters above mean sea level: high water. The sea's
 * clock starts at 0 and runs on by each frame's length before the frame, so the swell
 * moves over the bubbles and each is gone where the surface is when it gets there.
 */
const TIDE = 0.14

/** How far east the dives start, in meters: two short of the map's east seam. */
const EAST = 238

/** How far down the map the dives are, in meters: its middle, far from the ice. */
const SOUTH = 120

/**
 * Runs the bubbles through a scripted dive and records what shows after each frame.
 *
 * @param {number} seed - Seed of the script; the stream draws from the seed after it.
 * @param {number} depth - How deep the diver's head goes at most, in meters.
 * @param {{ frames?: number, frameLengths?: number[], everyBubble?: boolean }} [how] -
 *   How many frames the dive lasts and the frame lengths it mixes, in seconds, and
 *   whether to record every bubble as `[x, y, z, radius]`, those not in the water too.
 * @returns {{ args: unknown[], result: unknown }} Mean sea level, the stream's seed, the
 *   script, the tide and the map's width and depth in meters and, frame by frame, every
 *   bubble in the water as `[index, x, y, z, radius]`.
 */
function dive(
  seed, depth, { frames = FRAMES, frameLengths = FRAME_LENGTHS, everyBubble = false } = {},
) {
  const script = mulberry32(seed)
  const sea = Object.assign(createSea(MAP), { tide: TIDE })
  const stream = createBubbleStream(SURFACE, sea.riseAt, mulberry32(seed + 1000), {
    width: MAP.widthTiles * MAP.tileSizeMeters, depth: MAP.heightTiles * MAP.tileSizeMeters,
  })
  const steps = []
  const shown = []
  let diving = true
  let head = SURFACE - 1

  for (let frame = 0; frame < frames; frame++) {
    const dt = frameLengths[Math.floor(script() * frameLengths.length)]

    // Now and then the diver goes under or comes up, and under water it drifts about.
    if (script() < 0.004) {
      diving = !diving
    }

    head = diving ? Math.max(-depth, head - between(script, 0, 0.05)) : SURFACE + 0.3

    // The diver drifts east from two meters short of the map's east seam and is handed
    // over wrapped, so it crosses the seam with bubbles in the water.
    const east = wrapCoord(EAST + frame * 0.01, MAP.widthTiles * MAP.tileSizeMeters)
    const step = [dt, east, head, SOUTH + between(script, -1, 1), diving]

    steps.push(step)
    sea.seconds += dt

    const now = stream(dt, step[1], head, step[3], diving)

    shown.push(everyBubble
      ? now.map((bubble) => [bubble.x, bubble.y, bubble.z, bubble.radius])
      : now.flatMap((bubble, index) =>
        (bubble.radius > 0 ? [[index, bubble.x, bubble.y, bubble.z, bubble.radius]] : [])))
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([
      SURFACE, seed + 1000, steps, TIDE,
      MAP.widthTiles * MAP.tileSizeMeters, MAP.heightTiles * MAP.tileSizeMeters,
    ])),
    result: encodeValue(shown),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/bubble-stream.js',
  tracked: true,
  build() {
    const dives = [dive(SEEDS[0], 1.5), dive(SEEDS[1], 6), dive(SEEDS[2], 14)]
    const breathed = dives.reduce((sum, { result }) =>
      sum + /** @type {unknown[][]} */ (result).filter((frame) => frame.length > 0).length, 0)

    if (breathed < FRAMES) {
      throw new Error(`bubbles: only ${breathed} frames of the dives show a bubble`)
    }

    // A diver whose mouth is no deeper than a bubble is gone by, whatever the sea is
    // doing: every bubble is breathed out already gone, and none shows. The surface never
    // stands higher than the tide and the swell's most, so that far up, less the depth a
    // bubble is gone by, is always out of the bubbles' water: a depth below zero.
    const atTheSurface = dive(SEED_AT_THE_SURFACE, GONE_BELOW_SURFACE - TIDE - SWELL_MOST)

    if (/** @type {unknown[][]} */ (atTheSurface.result).some((frame) => frame.length > 0)) {
      throw new Error('bubbles: a bubble breathed out where bubbles are gone was shown')
    }

    // A dive long enough that the stream runs out of bubbles and takes its first again.
    const long = dive(SEED_LONG, 6, { frameLengths: LONG_FRAME_LENGTHS })
    const shows = /** @type {number[][][]} */ (long.result)
      .map((frame) => new Set(frame.map(([index]) => index)))
    const last = shows.findIndex((frame) => frame.has(BUBBLE_COUNT - 1))
    const again = shows.findIndex((frame, at) =>
      last >= 0 && at > last && frame.has(0) && !shows[at - 1].has(0))

    if (again < 0) {
      throw new Error('bubbles: the long dive never comes round to its first bubble again')
    }

    // The first moments of a dive with every bubble recorded: most have yet to be
    // breathed out, and wait above the surface where they do not rise.
    const everyBubble = dive(
      SEED_EVERY_BUBBLE, 6, { frames: EVERY_BUBBLE_FRAMES, everyBubble: true },
    )
    const waiting = /** @type {number[][][]} */ (everyBubble.result)
      .flat().filter(([, y, , radius]) => y > SURFACE && radius === 0).length

    if (waiting < EVERY_BUBBLE_FRAMES * BUBBLE_COUNT / 2) {
      throw new Error(`bubbles: only ${waiting} records of a bubble waiting to be breathed out`)
    }

    return {
      constants: encodeValue({ BUBBLE_COUNT, BUBBLE_COLOR, BUBBLE_ROUGHNESS, BUBBLE_OPACITY }),
      groups: { dives: [...dives, atTheSurface, long], everyBubble: [everyBubble] },
    }
  },
}
