// @ts-check

import {
  createBirdFlock, FLOCK, GULL_COLOR, INLAND_COLOR,
} from '../../../renderer/wildlife/bird-flock.js'
import { facing, stepAcross } from '../../../renderer/facing.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the scripted days. */
const SEEDS = [1601, 1602, 1603]

/** Frames in each scripted day, and how often the flock is recorded, to keep the file small. */
const FRAMES = 320
const RECORD_EVERY = 4

/**
 * A bird turns to face the way it went only if it moved this far, squared, in meters:
 * `MOVED` in bird-flock.js. One step in `STEPS_KEPT` of those recorded is kept for the
 * `headings` group.
 */
const MOVED = 1e-8
const STEPS_KEPT = 3

/** Frame lengths a day mixes, in seconds: the usual ones, none, a stall and a long one. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0, 0.7, 4]

/**
 * How much of the flock is flying: none, on the line it shows from and a hair either
 * side, shares that fall on a whole bird and beside one, all of it and more.
 */
const OUT = [
  0, 0.02, 0.020000000000000004, 0.019999999999999997, 0.0625, 0.06, 0.5, 0.53, 1, 1, 1.5,
]

/** How near the sea the flock is: inland, on the coast, between, and beyond either. */
const COAST = [0, 0, 1, 1, 0.5, -0.5, 2]

/**
 * Frames no day of the game holds. `[dt, cx, cy, cz, out, coast]` each.
 */
const ODD_FRAMES = [
  [0.1, 1, 2, 3, 1, 0], [0.1, NaN, 2, 3, 1, 0], [0.1, 1, 2, 3, 1, 0], [0.1, 1, Infinity, 3, 1, 1],
  [0.1, -0, -0, -0, 1, -0], [0.1, 1, 2, 3, NaN, 0], [0.1, 1e6 + 0.3, 900, -1e6, Infinity, 0],
  [0.1, 1, 2, 3, 1, NaN], [0.1, 1, 2, 3, 1, 0], [Infinity, 1, 2, 3, 1, 0], [0.1, 1, 2, 3, 1, 0],
  [NaN, 1, 2, 3, 1, 0], [0.1, 1, 2, 3, 1, 0],
]

/**
 * How far the map of this fixture runs before it repeats, east and south, in meters: two
 * sizes, so that an axis taken for the other shows.
 */
const MAP = Object.freeze({ width: 640, depth: 480 })

/** The chance, each frame, that the viewer is handed over a whole map or two away. */
const HANDED_OVER = 0.04

/**
 * Plays frames to the flock and records it after one frame in `every`.
 *
 * @param {number[][]} frames - `[dt, cx, cy, cz, out, coast]` for each frame.
 * @param {number} every - Records the flock after one frame in this many.
 * @returns {{ args: unknown[], result: unknown, steps: number[][], kept: number,
 *   high: number, low: number }} The frames and, after each recorded one,
 *   `[visible, shore, birds]` with every bird as `[visible, x, y, z, turned, flap]`:
 *   `turned` says whether it turned to face the way it went. Its heading is not among
 *   them: it comes of two places a step apart, and is held to `facing` over `steps`, the
 *   steps `[east, south]` of the birds that turned. Then in how many frames a bird kept
 *   its heading because it had not moved, and in how many the flock's height was set by
 *   the camera and by its own ceiling.
 */
function play(frames, every) {
  const flock = createBirdFlock(MAP)
  const recorded = []
  /** @type {number[][]} */
  const steps = []
  let kept = 0
  let high = 0
  let low = 0
  let before = Array.from({ length: FLOCK }, () => [0, 0, 0, 0])

  frames.forEach(([dt, cx, cy, cz, out, coast], at) => {
    const shown = flock(dt, cx, cy, cz, out, coast)
    const turned = shown.birds.map((bird, index) => {
      const [x, y, z, heading] = before[index]
      // The step is measured the nearest way round the map, as the rule measures it.
      const step = [
        stepAcross(bird.x, x, MAP.width), bird.y - y, stepAcross(bird.z, z, MAP.depth),
      ]
      const moved = step[0] * step[0] + step[1] * step[1] + step[2] * step[2] > MOVED

      // The rule is run again on the step the bird took: a heading that was kept when
      // it should have turned, or the other way about, shows here.
      if (!Object.is(bird.heading, moved ? facing(step[0], step[2]) : heading)) {
        throw new Error(`birds: bird ${index} faces ${bird.heading} after going ${step}`)
      }

      if (moved && at % every === 0) {
        steps.push([step[0], step[2]])
      }

      return moved
    })

    kept += at > 0 && !turned[0] ? 1 : 0
    before = shown.birds.map((bird) => [bird.x, bird.y, bird.z, bird.heading])
    // The flock's middle is the camera's height and a little when the camera is high.
    high += cy > 200 ? 1 : 0
    low += cy < 20 ? 1 : 0

    if (at % every === 0) {
      recorded.push([shown.visible, shown.shore, shown.birds.map((bird, index) =>
        [bird.visible, bird.x, bird.y, bird.z, turned[index], bird.flap])])
    }
  })

  return {
    args: /** @type {unknown[]} */ (encodeValue([frames, every, [MAP.width, MAP.depth]])),
    result: encodeValue(recorded),
    steps,
    kept,
    high,
    low,
  }
}

/**
 * Scripts a day: the camera moves, now low and now on a mountain, the weather changes
 * how much of the flock flies and the coast comes and goes.
 *
 * @param {number} seed - Seed of the script.
 * @returns {number[][]} `[dt, cx, cy, cz, out, coast]` for each frame.
 */
function day(seed) {
  const random = mulberry32(seed)
  let x = between(random, -400, 400)
  let z = between(random, -400, 400)
  let y = 5
  let out = 1
  let coast = 0

  return Array.from({ length: FRAMES }, () => {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

    // In a frame of no length the camera stands still, so no bird moves and each keeps
    // the heading it had.
    const moved = dt === 0 ? 0 : 1

    x += between(random, -0.5, 0.5) * moved
    z += between(random, -0.5, 0.5) * moved

    // Now and then the same place is handed over a whole map or two away, as a place
    // that has been wrapped is: nothing turns to face the way across the map.
    if (random() < HANDED_OVER) {
      x += [-1, 1, 2][Math.floor(random() * 3)] * MAP.width
      z += [1, -2, 0][Math.floor(random() * 3)] * MAP.depth
    }
    y = random() < 0.03 * moved ? [5, 12, 44, 300][Math.floor(random() * 4)] : y
    out = random() < 0.08 ? OUT[Math.floor(random() * OUT.length)] : out
    coast = random() < 0.05 ? COAST[Math.floor(random() * COAST.length)] : coast

    return [dt, x, y, z, out, coast]
  })
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/bird-flock.js',
  tracked: true,
  build() {
    const days = SEEDS.map((seed) => play(day(seed), RECORD_EVERY))
    const total = (/** @type {'kept' | 'high' | 'low'} */ what) =>
      days.reduce((sum, run) => sum + run[what], 0)

    if (total('kept') < 20 || total('high') < 20 || total('low') < 100) {
      throw new Error(`birds: ${total('kept')} frames where a bird keeps its heading, ${
        total('high')} with the camera high and ${total('low')} with it low`)
    }

    // How many birds are out at each share, one frame each from a fresh flock.
    const shares = OUT.map((out) => play([[0.25, 3, 4, 5, out, 0]], 1))

    return {
      constants: encodeValue({ FLOCK, INLAND_COLOR, GULL_COLOR }),
      groups: {
        days: days.map(({ args, result }) => ({ args, result })),
        shares: shares.map(({ args, result }) => ({ args, result })),
        oddDays: [play(ODD_FRAMES, 1)].map(({ args, result }) => ({ args, result })),
        headings: table(facing, [
          ...days.flatMap((run) => run.steps).filter((_, at) => at % STEPS_KEPT === 0),
          ...play(ODD_FRAMES, 1).steps,
        ]),
      },
    }
  },
}
