// @ts-check

import { facing, stepAcross } from '../../../renderer/facing.js'
import { createFishSchool, FISH_COLORS, SCHOOL } from '../../../renderer/wildlife/fish-school.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds of the scripted dives. */
const SEEDS = [1701, 1702, 1703]

/** Frames in each scripted dive, and how often the school is recorded, to keep the file small. */
const FRAMES = 200
const RECORD_EVERY = 4

/** Frame lengths a dive mixes, in seconds: the usual ones, none, a stall and a long one. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0.7, 4]

/** Where the made-up world's sea is deepest, in meters east and south, and the map's side. */
const DEEPEST = [17.5, 0]
const MAP_METERS = 240
const MAP = Object.freeze({ width: MAP_METERS, depth: MAP_METERS })

/** The chance, each frame, that the viewer is handed over a whole map or two away. */
const HANDED_OVER = 0.04

/** One step in this many of those recorded is kept for the `headings` group. */
const STEPS_KEPT = 4

/** Frames no dive of the game holds. `[dt, cx, cz, underwater]` each. */
const ODD_FRAMES = [
  [0.1, 10, 20, true], [0.1, NaN, 20, true], [0.1, 10, 20, true], [0.1, 10, Infinity, true],
  [0.1, -0, -0, true], [0.1, 1e6 + 0.3, -1e6, true], [0.1, 10, 20, false],
  [Infinity, 10, 20, true], [0.1, 10, 20, true], [NaN, 10, 20, true], [0.1, 10, 20, true],
]

/**
 * The seabed of the dives is read at places this many to the meter: a power of two, so
 * that a place on the lattice is a number of its own.
 */
const SEABED_STEPS = 16

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/fish-school.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const ts = world.manifest.tileSizeMeters
    // A fish's place agrees with the Rust port's only as closely as a sine and a cosine
    // do, and the seabed under a place a hair off can differ by a larger share of a
    // small height than that. So the seabed of this fixture is read at the nearest
    // `1 / SEABED_STEPS` of a meter, which is the same place for both.
    const stepped = (/** @type {number} */ meters) =>
      Math.round(meters * SEABED_STEPS) / SEABED_STEPS
    const floorAt = (/** @type {number} */ x, /** @type {number} */ z) =>
      sampler.heightAt(stepped(x) / ts, stepped(z) / ts) * ts

    /**
     * Plays frames to a school over the made-up world's seabed.
     *
     * @param {any[][]} frames - `[dt, cx, cz, underwater]` for each frame.
     * @param {number} every - Records the school after one frame in this many.
     * @returns {{ args: unknown[], result: unknown, steps: number[][], swimming: number,
     *   aground: number, shallow: number }} The frames and, after each recorded one,
     *   `[visible, fish]` with every fish as `[visible, x, y, z, tail]`. A fish's heading
     *   is not among them: it comes of two places a step apart, and is held to `facing`
     *   over `steps`, the steps `[east, south]` the fish took in the recorded frames. Then
     *   how many fish, over all the frames under water, had water to swim in, had none,
     *   and had water but less than the least the school spreads through.
     */
    const play = (frames, every) => {
      const school = createFishSchool(MAP)
      const recorded = []
      /** @type {number[][]} */
      const steps = []
      let before = Array.from({ length: SCHOOL }, () => [0, 0, 0])
      let swimming = 0
      let aground = 0
      let shallow = 0

      frames.forEach(([dt, cx, cz, underwater], at) => {
        const shown = school.update(dt, cx, cz, underwater, floorAt)

        shown.fish.forEach((fish, index) => {
          const [x, z, heading] = before[index]
          // The step is measured the nearest way round the map, as the rule measures it.
          const step = [stepAcross(fish.x, x, MAP.width), stepAcross(fish.z, z, MAP.depth)]

          // The rule is run again on the step the fish took: a heading that was kept, or
          // taken from another step, shows here.
          if (!Object.is(fish.heading, underwater ? facing(step[0], step[1]) : heading)) {
            throw new Error(`fish: fish ${index} faces ${fish.heading} after going ${step}`)
          }

          if (underwater && at % every === 0) {
            steps.push(step)
          }
        })
        before = shown.fish.map((fish) => [fish.x, fish.z, fish.heading])

        if (underwater) {
          swimming += shown.fish.filter((fish) => fish.visible).length
          aground += shown.fish.filter((fish) => !fish.visible).length
          shallow += shown.fish.filter((fish) =>
            fish.visible && floorAt(fish.x, fish.z) > -1.5).length
        }

        if (at % every === 0) {
          recorded.push([shown.visible, shown.fish.map((fish) =>
            [fish.visible, fish.x, fish.y, fish.z, fish.tail])])
        }
      })

      return {
        args: /** @type {unknown[]} */ (encodeValue([frames, every, [MAP.width, MAP.depth]])),
        result: encodeValue(recorded),
        steps,
        swimming,
        aground,
        shallow,
      }
    }

    /**
     * Scripts a dive: the camera drifts over the map, now under the sea and now above it.
     *
     * @param {number} seed - Seed of the script.
     * @returns {any[][]} `[dt, cx, cz, underwater]` for each frame.
     */
    const dive = (seed) => {
      const random = mulberry32(seed)
      // Over the deepest water of the made-up map, on the map itself or a few maps off.
      let x = DEEPEST[0] + Math.floor(between(random, -2, 3)) * MAP_METERS
      let z = DEEPEST[1] + Math.floor(between(random, -2, 3)) * MAP_METERS
      let under = true

      return Array.from({ length: FRAMES }, () => {
        const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

        x += between(random, -0.3, 0.9)
        z += between(random, -0.6, 0.3)

        // Now and then the same place is handed over a whole map or two away, as a place
        // that has been wrapped is: nothing turns to face the way across the map.
        if (random() < HANDED_OVER) {
          x += [-1, 1, 2][Math.floor(random() * 3)] * MAP.width
          z += [1, -2, 0][Math.floor(random() * 3)] * MAP.depth
        }
        under = random() < 0.04 ? !under : under

        return [dt, x, z, under]
      })
    }

    const dives = SEEDS.map((seed) => play(dive(seed), RECORD_EVERY))
    const total = (/** @type {'swimming' | 'aground' | 'shallow'} */ what) =>
      dives.reduce((sum, run) => sum + run[what], 0)

    if (total('swimming') < 1000 || total('aground') < 300 || total('shallow') < 20) {
      throw new Error(`fish: ${total('swimming')} fish swimming, ${total('aground')} aground and ${
        total('shallow')} in the shallowest water`)
    }

    return {
      constants: encodeValue({ SCHOOL, FISH_COLORS: [...FISH_COLORS] }),
      sizes: encodeValue(createFishSchool(MAP).sizes),
      groups: {
        dives: dives.map(({ args, result }) => ({ args, result })),
        oddDives: [play(ODD_FRAMES, 1)].map(({ args, result }) => ({ args, result })),
        headings: table(facing, [
          ...dives.flatMap((run) => run.steps).filter((_, at) => at % STEPS_KEPT === 0),
          ...play(ODD_FRAMES, 1).steps,
        ]),
      },
    }
  },
}
