// @ts-check

import {
  createInsectSwarm, GLOW_COLOR, GROWTH, insectsWanted, SWARM, SWARM_RANGE, WING_COLORS,
} from '../../../renderer/wildlife/insect-swarm.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { createRulesWorld, TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn weather and of the scripted walks. */
const SEED_WANTED = 1801
const SEEDS = [1802, 1803, 1804]

/** Frames in each scripted walk, and how often the swarm is recorded, to keep the file small. */
const FRAMES = 200
const RECORD_EVERY = 8

/** Frame lengths a walk mixes, in seconds: the usual ones, none, a stall and a long one. */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0.7, 4]

/**
 * How much daylight there is: none, the line night ends at and a hair either side, where
 * every butterfly is out and a hair either side, full day, and what the sky never gives.
 */
const DAYLIGHT = [
  0, -0, 0.29999999999999993, 0.3, 0.30000000000000004, 0.45, 0.6333333333333333,
  0.6333333333333334, 0.64, 1, 1.5, -0.2, NaN,
]

/** How calm and dry the air is. */
const CALM = [0, 0.4, 1, NaN]

/** Country no terrain of the catalog names, and the empty name the avatar has under water. */
const NO_COUNTRY = ['', 'Grass', 'constructor', 'lava']

/** Frames no walk of the game holds. `[dt, x, z, terrain, day, calm]` each. */
const ODD_FRAMES = [
  [0.5, 10, 20, 'grass', 1, 1], [0.5, NaN, 20, 'grass', 1, 1], [0.5, 10, 20, 'grass', 1, 1],
  [0.5, 10, Infinity, 'grass', 0, 1], [0.5, -0, -0, 'grass', 0, 1],
  [0.5, 1e6 + 0.3, -1e6, 'grass', 0, 1], [0.5, 10, 20, 'grass', NaN, 1],
  [0.5, 10, 20, 'grass', 1, 1], [0.5, 10, 20, 'grass', 1, NaN], [0.5, 10, 20, 'grass', 1, 1],
  [Infinity, 10, 20, 'grass', 1, 1], [0.5, 10, 20, 'grass', 1, 1], [NaN, 10, 20, 'grass', 1, 1],
  [0.5, 10, 20, 'grass', 1, 1],
]

/** The chance, each frame, that the viewer is handed over a whole map or two away. */
const HANDED_OVER = 0.04

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/insect-swarm.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const ts = world.manifest.tileSizeMeters
    const groundAt = (/** @type {number} */ x, /** @type {number} */ z) =>
      sampler.heightAt(x / ts, z / ts) * ts
    // The made-up world's own size, 240 m, which the swarm's square of 32 m does not
    // divide: the square is fitted to it.
    const MAP = Object.freeze({
      width: world.manifest.widthTiles * ts, depth: world.manifest.heightTiles * ts,
    })

    /**
     * Plays frames to a swarm over the made-up world's ground.
     *
     * @param {any[][]} frames - `[dt, x, z, terrain, day, calm]` for each frame.
     * @param {number} every - Records the swarm after one frame in this many.
     * @returns {{ args: unknown[], result: unknown, fireflies: number, butterflies: number,
     *   waiting: number }} The frames and, after each recorded one,
     *   `[visible, night, insects]` with every insect as
     *   `[x, y, z, width, height, depth]`; and how many recorded insects were fireflies,
     *   butterflies and not out.
     */
    const play = (frames, every) => {
      const swarm = createInsectSwarm(MAP)
      const recorded = []
      let fireflies = 0
      let butterflies = 0
      let waiting = 0

      frames.forEach(([dt, x, z, terrain, day, calm], at) => {
        const shown = swarm(dt, x, z, terrain, day, calm, groundAt)

        if (at % every === 0) {
          fireflies += shown.insects.filter((insect) => insect.width > 0 && shown.night).length
          butterflies += shown.insects.filter((insect) => insect.depth === 1).length
          waiting += shown.insects.filter((insect) => insect.width === 0).length
          recorded.push([shown.visible, shown.night, shown.insects.map((insect) =>
            [insect.x, insect.y, insect.z, insect.width, insect.height, insect.depth])])
        }
      })

      return {
        args: /** @type {unknown[]} */ (encodeValue([frames, every, [MAP.width, MAP.depth]])),
        result: encodeValue(recorded),
        fireflies,
        butterflies,
        waiting,
      }
    }

    /**
     * Scripts a walk through a day and a night: the avatar goes far enough for insects
     * left behind to turn up ahead, and the country, the light and the weather change.
     *
     * @param {number} seed - Seed of the script.
     * @returns {any[][]} `[dt, x, z, terrain, day, calm]` for each frame.
     */
    const walk = (seed) => {
      const random = mulberry32(seed)
      let x = between(random, -400, 400)
      let z = between(random, -400, 400)
      let terrain = 'grass'
      let day = 1
      let calm = 1

      return Array.from({ length: FRAMES }, () => {
        const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

        x += between(random, -1, 3)
        z += between(random, -3, 1)

        // Now and then the same place is handed over a whole map or two away, as a place
        // that has been wrapped is: the insects are where they were.
        if (random() < HANDED_OVER) {
          x += [-1, 1, 2][Math.floor(random() * 3)] * MAP.width
          z += [1, -2, 0][Math.floor(random() * 3)] * MAP.depth
        }
        terrain = random() < 0.04 ? ['grass', 'road', 'snow', ''][Math.floor(random() * 4)] : terrain
        day = random() < 0.05 ? DAYLIGHT[Math.floor(random() * 10)] : day
        calm = random() < 0.05 ? [0, 0.4, 1, 1][Math.floor(random() * 4)] : calm

        return [dt, x, z, terrain, day, calm]
      })
    }

    const walks = SEEDS.map((seed) => play(walk(seed), RECORD_EVERY))
    const total = (/** @type {'fireflies' | 'butterflies' | 'waiting'} */ what) =>
      walks.reduce((sum, run) => sum + run[what], 0)

    if (total('fireflies') < 200 || total('butterflies') < 200 || total('waiting') < 200) {
      throw new Error(`insects: ${total('fireflies')} fireflies, ${total('butterflies')
      } butterflies and ${total('waiting')} not out`)
    }

    return {
      constants: encodeValue({
        SWARM, SWARM_RANGE, GLOW_COLOR, GROWTH: [...GROWTH], WING_COLORS: [...WING_COLORS],
      }),
      groups: {
        insectsWanted: covering('insectsWanted', table(insectsWanted, [
          ...cross([...TERRAIN_IDS, ...NO_COUNTRY], DAYLIGHT, [1]),
          ...cross(['grass', 'snow'], DAYLIGHT, CALM),
          ...seeded(SEED_WANTED, 60, (random) =>
            [GROWTH[Math.floor(random() * GROWTH.length)], random(), random()]),
        ]), {
          'no insects fly over bare country': [100, (wanted, [terrain]) =>
            wanted === 0 && !GROWTH.includes(terrain.slice(4))],
          'every firefly is out': [9, (wanted, [, day]) => wanted === 1 && day < 0.3],
          'butterflies are coming out': [9, (wanted) => wanted > 0 && wanted < 0.6],
          'every butterfly is out': [9, (wanted) => wanted === 0.6],
        }),
        walks: walks.map(({ args, result }) => ({ args, result })),
        oddWalks: [play(ODD_FRAMES, 1)].map(({ args, result }) => ({ args, result })),
      },
    }
  },
}
