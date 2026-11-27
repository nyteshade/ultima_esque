// @ts-check

import { BAT_COLOR, BAT_COUNT, createBatColony } from '../../../renderer/wildlife/bat-colony.js'
import { facing, stepAcross } from '../../../renderer/facing.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the scripted evenings. */
const SEEDS = [1501, 1502, 1503]

/** Frames in each scripted evening. */
const FRAMES = 150

/** One step in this many of those the bats take is kept for the `headings` group. */
const STEPS_KEPT = 5

/** Frame lengths an evening mixes, in seconds: the usual ones, none, a stall and a long one. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0.7, 4]

/**
 * How much the bats are out: not at all, on the line they show from, a hair either side
 * of it, wholly, and more than wholly.
 */
const OUT = [0, 0.2, 0.20000000000000004, 0.19999999999999998, 0.5, 1, 1, 1, 1.5]

/**
 * Frames no evening of the game holds: a place, a share or a frame length that is not a
 * number or is endless. `[dt, x, y, z, out]` each.
 */
const ODD_FRAMES = [
  [0.1, 1, 2, 3, 1], [0.1, NaN, 2, 3, 1], [0.1, 1, 2, 3, 1], [0.1, 1, Infinity, 3, 1],
  [0.1, -0, -0, -0, 1], [0.1, 1, 2, 3, NaN], [0.1, 1e6 + 0.3, 2, -1e6, Infinity],
  [0, 1, 2, 3, 1], [0.1, 1, 2, 3, -1], [Infinity, 1, 2, 3, 1], [0.1, 1, 2, 3, 1],
  [NaN, 1, 2, 3, 1], [0.1, 1, 2, 3, 1],
]

/**
 * How far the map of this fixture runs before it repeats, east and south, in meters: two
 * sizes, so that an axis taken for the other shows.
 */
const MAP = Object.freeze({ width: 640, depth: 480 })

/** The chance, each frame, that the viewer is handed over a whole map or two away. */
const HANDED_OVER = 0.04

/**
 * Plays frames to the colony and records every bat after each.
 *
 * @param {number[][]} frames - `[dt, x, y, z, out]` for each frame.
 * @returns {{ args: unknown[], result: unknown, steps: number[][], shown: number,
 *   hidden: number }} The frames and, after each, every bat as `[visible, x, y, z, wing]`.
 *   A bat's heading is not among them: it comes of two places a step apart, and is held
 *   to `facing` over `steps`, every step `[east, south]` a bat out took. Then in how many
 *   frames the bats were out and in how many not.
 */
function play(frames) {
  const colony = createBatColony(MAP)
  /** @type {number[][]} */
  const steps = []
  let before = Array.from({ length: BAT_COUNT }, () => [0, 0, 0])
  const recorded = frames.map(([dt, x, y, z, out]) => {
    const bats = colony(dt, x, y, z, out)

    bats.forEach((bat, index) => {
      // The step is measured the nearest way round the map, as the rule measures it.
      const step = [
        stepAcross(bat.x, before[index][0], MAP.width),
        stepAcross(bat.z, before[index][1], MAP.depth),
      ]

      // The rule is run again on the step it took: a heading that was kept, or taken
      // from another step, shows here.
      if (!Object.is(bat.heading, bat.visible ? facing(step[0], step[1]) : before[index][2])) {
        throw new Error(`bats: bat ${index} faces ${bat.heading} after going ${step}`)
      }

      if (bat.visible) {
        steps.push(step)
      }
    })
    before = bats.map((bat) => [bat.x, bat.z, bat.heading])

    return bats.map((bat) => [bat.visible, bat.x, bat.y, bat.z, bat.wing])
  })

  return {
    args: /** @type {unknown[]} */ (encodeValue([frames, [MAP.width, MAP.depth]])),
    result: encodeValue(recorded),
    steps,
    shown: recorded.filter((bats) => bats[0][0]).length,
    hidden: recorded.filter((bats) => !bats[0][0]).length,
  }
}

/**
 * Scripts an evening: the avatar wanders and the bats come and go.
 *
 * @param {number} seed - Seed of the script.
 * @returns {number[][]} `[dt, x, y, z, out]` for each frame.
 */
function evening(seed) {
  const random = mulberry32(seed)
  let x = between(random, -400, 400)
  let z = between(random, -400, 400)
  let out = 1

  return Array.from({ length: FRAMES }, () => {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

    x += between(random, -0.3, 0.3)
    z += between(random, -0.3, 0.3)

    // Now and then the same place is handed over a whole map or two away, as a place
    // that has been wrapped is: nothing turns to face the way across the map.
    if (random() < HANDED_OVER) {
      x += [-1, 1, 2][Math.floor(random() * 3)] * MAP.width
      z += [1, -2, 0][Math.floor(random() * 3)] * MAP.depth
    }
    out = random() < 0.1 ? OUT[Math.floor(random() * OUT.length)] : out

    return [dt, x, between(random, 1.5, 3), z, out]
  })
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/bat-colony.js',
  tracked: true,
  build() {
    const evenings = SEEDS.map((seed) => play(evening(seed)))

    for (const [at, { shown, hidden }] of evenings.entries()) {
      if (shown < 40 || hidden < 10) {
        throw new Error(`bats: evening ${at} has them out for ${shown} frames and in for ${hidden}`)
      }
    }

    // The line the bats show from, each side of it, one frame each from a fresh colony.
    const edges = OUT.map((out) => play([[0.25, 3, 4, 5, out]]))

    return {
      constants: encodeValue({ BAT_COUNT, BAT_COLOR }),
      groups: {
        evenings: evenings.map(({ args, result }) => ({ args, result })),
        edges: edges.map(({ args, result }) => ({ args, result })),
        oddEvenings: [play(ODD_FRAMES)].map(({ args, result }) => ({ args, result })),
        // One step in `STEPS_KEPT` of those the bats took, and every step of the odd frames.
        headings: table(facing, [
          ...evenings.flatMap((run) => run.steps).filter((_, at) => at % STEPS_KEPT === 0),
          ...play(ODD_FRAMES).steps,
        ]),
      },
    }
  },
}
