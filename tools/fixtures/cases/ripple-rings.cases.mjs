// @ts-check

import {
  createRippleRings, RING_BAND, RING_COUNT, RING_LIFE, RING_LIFT, RING_SIDES, ringGlow,
  ringRadius,
} from '../../../renderer/ripple-rings.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs and for each scripted run. */
const SEED_SHAPES = 971
const SEED_RUNS = [972, 973, 974]
const SEED_EVERY_RING = 975

/** Frames in each scripted run, and the frame lengths it mixes, in seconds. */
const FRAMES = 240

/** What shows is recorded after one frame in this many, to keep the fixture small. */
const RECORD_EVERY = 4
const FRAME_LENGTHS = [1 / 120, 1 / 60, 0.1, 0]

/**
 * How far the made-up map runs before it repeats, east and south, in meters. The
 * watcher the rings are spread round starts 4 m short of its east seam and 3 m past its
 * north one and is handed over wrapped, so it crosses both with rings on the water.
 */
const MAP = Object.freeze({ width: 256, depth: 192 })

/** A frame of a run in which the clock gives no answer: every length that is not one. */
const BROKEN_CLOCK = [NaN, Infinity, -Infinity, -0.25, 40]

/**
 * How much of its life a ring has had, 0–1: the start, the end, and between. The rule
 * never asks beyond 1; a hair inside it pins the last of the glow.
 */
const SPREADS = [0, 0.001, 0.25, 0.5, 0.75, 0.9999999999999999, 1]

/** Sizes the renderer asks for, in meters across. */
const SIZES = [0.5, 1.1, 2.2, 2.3, 2.4, 3.2, 4.2, 6, 9]

/**
 * Runs the rings through a script and records what shows after each frame.
 *
 * @param {number} seed - Seed of the script.
 * @param {number} perFrame - How many rings start in a frame, on average.
 * @param {boolean} [everyRing] - True to record every ring as `[x, z, radius, glow]`,
 *   those that have faded out as well, which are still handed to whoever draws them.
 * @returns {{ args: unknown[], result: unknown }} The script with how often what shows
 *   was recorded and, for each recorded frame, every ring still glowing as
 *   `[index, x, z, radius, glow]`.
 */
function run(seed, perFrame, everyRing = false) {
  const random = mulberry32(seed)
  const rings = createRippleRings(MAP)
  const steps = []
  const shown = []
  let [x, z] = [252, 3]

  for (let frame = 0; frame < FRAMES; frame++) {
    const starts = []

    for (let chance = perFrame; random() < chance; chance--) {
      starts.push([
        wrapCoord(x + between(random, -30, 30), MAP.width),
        wrapCoord(z + between(random, -30, 30), MAP.depth),
        between(random, 0.5, 9),
      ])
    }

    // Near the end of the run that records every ring the clock breaks, once each way.
    const broken = everyRing ? BROKEN_CLOCK[frame - (FRAMES - 40)] : undefined
    const dt = broken ?? FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

    x = wrapCoord(x + between(random, 0, 0.1), MAP.width)
    z = wrapCoord(z - between(random, 0, 0.08), MAP.depth)

    for (const [x, z, size] of starts) {
      rings.emit(x, z, size)
    }

    steps.push([dt, starts, x, z])

    const now = rings.update(dt, x, z)

    if (frame % RECORD_EVERY === 0) {
      shown.push(everyRing
        ? now.map((ring) => [ring.x, ring.z, ring.radius, ring.glow])
        : now.flatMap((ring, index) =>
          (ring.glow > 0 ? [[index, ring.x, ring.z, ring.radius, ring.glow]] : [])))
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([steps, RECORD_EVERY, [MAP.width, MAP.depth]])),
    result: encodeValue(shown),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/ripple-rings.js',
  tracked: true,
  build() {
    const everyRing = run(SEED_EVERY_RING, 0.5, true)
    const frames = /** @type {number[][][]} */ (everyRing.result)
    // A ring that glowed in one recorded frame and is out in a later one has lived its
    // whole life in the run: that is the ring a rule which let it age on would get wrong.
    const livedOut = frames[0].filter((_, index) =>
      frames.some((frame, at) => frame[index][3] > 0
        && frames.slice(at + 1).some((later) => later[index][3] === 0))).length

    if (livedOut < 10) {
      throw new Error(`ripple rings: only ${livedOut} rings fade right out, and it needs 10`)
    }

    return {
      constants: { RING_COUNT, RING_LIFE, RING_LIFT, RING_BAND, RING_SIDES },
      groups: {
        ringRadius: table(ringRadius, [
          ...cross(SIZES, SPREADS),
          ...seeded(SEED_SHAPES, 100, (random) => [between(random, 0.5, 9), random()]),
        ]),
        ringGlow: table(ringGlow, [
          ...SPREADS.map((spread) => [spread]),
          ...seeded(SEED_SHAPES, 100, (random) => [random()]),
        ]),
        // A few rings at a time, a steady patter, and more than can be shown at once, so
        // that new rings take the place of old ones still spreading.
        rings: [run(SEED_RUNS[0], 0.05), run(SEED_RUNS[1], 0.5), run(SEED_RUNS[2], 2.6)],
        // The same, with every ring recorded: one that has faded out is still handed to
        // whoever draws it, with no glow, and must not go on growing or fading.
        everyRing: [everyRing],
      },
    }
  },
}
