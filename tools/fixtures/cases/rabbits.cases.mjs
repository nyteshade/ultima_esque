// @ts-check

import {
  createRabbitWarren, newRabbit, RABBIT_COATS, RABBIT_HOME, rabbitLand, stepRabbit, WARREN,
  WHITE_COUNTRY, WINTER_COAT,
} from '../../../renderer/wildlife/rabbit-warren.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { ODD_PLACES, placesOver } from '../rules-places.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn places and of the scripted walks. */
const SEED_PLACES = 2201
const SEEDS = [2202, 2203, 2204]

/** Frames in each scripted walk, and how often the warren is recorded, to keep the file small. */
const FRAMES = 700
const RECORD_EVERY = 10

/**
 * Frame lengths a walk mixes, in seconds: the usual ones, none, a stall, which is taken
 * as the longest step, and one that is not a number, which is taken as none.
 */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0.9, 1 / 60, NaN]

/**
 * How willing rabbits are to be out: not at all, on the line they show from and a hair
 * either side, and wholly.
 */
const OUT = [0, 0.3, 0.30000000000000004, 0.29999999999999993, 1, 1, 1, 1, NaN]

/** The nearest the avatar of a scripted walk comes to a rabbit, in meters. */
const CLOSEST = 3

/** A step in which nothing is drawn and nothing is new is kept one time in this many. */
const QUIET_KEPT = 40

/** A step in which no ground is found for a rabbit is kept one time in this many. */
const UNFOUND_KEPT = 12

/** Sea levels, in tiles, that move the line a rabbit's ground must be above. */
const SEA_LEVELS = [0, 0.2, -0.2, NaN]

/**
 * @param {import('../../../renderer/wildlife/rabbit-warren.js').Rabbit} rabbit - A rabbit.
 * @returns {unknown[]} Everything about it, in a fixed order.
 */
function listed(rabbit) {
  return [
    rabbit.x, rabbit.z, rabbit.placed, rabbit.turn, rabbit.fear, rabbit.hop, rabbit.rest,
    rabbit.white, rabbit.visible, rabbit.y, rabbit.leap, rabbit.tilt, rabbit.ears,
  ]
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/rabbit-warren.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const { manifest } = world
    const ts = manifest.tileSizeMeters
    const blocked = (/** @type {number} */ x, /** @type {number} */ y) =>
      sampler.blockedAt(x, y) >= 0.5
    const land = rabbitLand(manifest, sampler, blocked)
    /** @type {{ args: unknown[], result: unknown }[]} */
    const steps = []

    /**
     * Scripts a walk among the rabbits and plays it: the avatar makes for the nearest
     * rabbit, so that it bolts, and now and then is somewhere else altogether, so that
     * the rabbits are lost and found again.
     *
     * @param {number} seed - Seed of the script; the rabbits' own draws come of it plus
     *   one thousand.
     * @returns {{ args: unknown[], result: unknown }} The seed of the rabbits' draws
     *   and `[dt, x, z, out]` for each frame; after each recorded frame every rabbit as
     *   `[visible, placed, x, z, leap, white]`. The steps worth holding one by one are
     *   added to `steps`.
     */
    const walk = (seed) => {
      const script = mulberry32(seed)
      const random = mulberry32(seed + 1000)
      const whole = createRabbitWarren(manifest, sampler, blocked, mulberry32(seed + 1000))
      const rabbits = Array.from({ length: WARREN }, (_, index) => newRabbit(index))
      const frames = []
      const recorded = []
      let x = between(script, 0, 240)
      let z = between(script, 0, 240)
      let out = 1
      let quiet = 0
      let unfounded = 0

      for (let frame = 0; frame < FRAMES; frame++) {
        const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]
        const near = rabbits.filter((rabbit) => rabbit.placed).sort((a, b) =>
          Math.hypot(a.x - x, a.z - z) - Math.hypot(b.x - x, b.z - z))[0]

        if (script() < 0.012) {
          // Somewhere else altogether: far up the map, in the snows, or off its edge.
          x = between(script, -300, 500)
          z = [between(script, -300, 500), between(script, 0, 12), 236][Math.floor(script() * 3)]
        }
        else if (script() < 0.012) {
          // The same place, handed over a whole map or two away: the rabbits come along.
          x += [-1, 1, 2][Math.floor(script() * 3)] * land.width
          z += [0, 1, -3][Math.floor(script() * 3)] * land.depth
        }
        else if (script() < 0.012) {
          // Off at once, further than a rabbit is kept and less than half the map: the
          // rabbits are left behind, and no copy of them is nearer.
          x += between(script, 85, 110) * (script() < 0.5 ? 1 : -1)
        }
        else if (near) {
          const away = Math.hypot(near.x - x, near.z - z)

          // Not right up to it: which way a rabbit bolts from someone standing on it is
          // anybody's guess, and a guess is nothing to hold a port to.
          const step = Math.min(Math.max(away - CLOSEST, 0), 0.5)

          x += (near.x - x) / away * step
          z += (near.z - z) / away * step
        }

        out = script() < 0.03 ? OUT[Math.floor(script() * OUT.length)] : out
        frames.push([dt, x, z, out])

        rabbits.forEach((rabbit) => {
          const before = listed(rabbit)
          /** @type {number[]} */
          const draws = []

          stepRabbit(rabbit, dt, x, z, out, land, () => {
            draws.push(random())

            return draws[draws.length - 1]
          })

          const after = listed(rabbit)
          const eventful = draws.length > 0 || after[2] !== before[2] || after[8] !== before[8]
            || (after[3] !== before[3]) || (after[4] > 0 && dt > 0)

          // A rabbit for which no ground is found, which is most frames of most rabbits.
          const unfound = !before[2] && !after[2]
          const balked = draws.length === 0 && after[3] !== before[3]

          quiet += eventful ? 0 : 1
          unfounded += unfound ? 1 : 0

          const kept = unfound
            ? unfounded % UNFOUND_KEPT === 0
            : eventful ? balked || frame % 3 === 0 : quiet % QUIET_KEPT === 0

          if (kept) {
            steps.push({
              args: /** @type {unknown[]} */ (encodeValue([before, dt, x, z, out, draws])),
              result: encodeValue(after),
            })
          }
        })

        // The warren as a whole takes the same steps, each rabbit in turn.
        if (JSON.stringify(encodeValue(whole(dt, x, z, out).map(listed)))
          !== JSON.stringify(encodeValue(rabbits.map(listed)))) {
          throw new Error(`rabbits: the warren and its rabbits part at frame ${frame}`)
        }

        if (frame % RECORD_EVERY === 0) {
          recorded.push(rabbits.map((rabbit) => [
            rabbit.visible, rabbit.placed, rabbit.x, rabbit.z, rabbit.leap, rabbit.white,
          ]))
        }
      }

      return {
        args: /** @type {unknown[]} */ (encodeValue([seed + 1000, frames, RECORD_EVERY])),
        result: encodeValue(recorded),
      }
    }

    const walks = SEEDS.map(walk)
    const places = [...ODD_PLACES, ...placesOver(manifest.widthTiles, 1.5, SEED_PLACES, 80)]
      .map(([x, y]) => [x * ts, y * ts])
    // What a step did, read from a rabbit before and after: see `listed` for the order.
    const drew = (/** @type {any[]} */ args) => args[5].length
    const placed = 2
    const turn = 3
    const fear = 4
    const hop = 5
    const white = 7
    const visible = 8

    return {
      constants: encodeValue({
        WARREN, RABBIT_HOME: [...RABBIT_HOME], WHITE_COUNTRY: [...WHITE_COUNTRY], WINTER_COAT,
        RABBIT_COATS: [...RABBIT_COATS],
      }),
      groups: {
        newRabbit: table((index) => listed(newRabbit(index)), [0, 1, 2, 3, 4, 5, 6].map((index) =>
          [index])),
        homely: covering('homely', table(
          (seaLevel, x, z) => rabbitLand({ ...manifest, seaLevel }, sampler, blocked).homely(x, z),
          [
            ...places.map((place) => [SEA_LEVELS[0], ...place]),
            ...SEA_LEVELS.slice(1).flatMap((level) =>
              places.filter((_, at) => at % 4 === 0).map((place) => [level, ...place])),
          ],
        ), {
          'a rabbit can be there': [40, (homely) => homely],
          'a rabbit cannot be there': [60, (homely) => !homely],
        }),
        white: covering('white', table(
          (x, z) => land.white(x, z),
          places.filter(([x, z]) => Number.isFinite(x) && Number.isFinite(z)),
        ), {
          'hares are white there': [20, (isWhite) => isWhite],
          'hares are brown there': [100, (isWhite) => !isWhite],
        }),
        steps: covering('steps', steps, {
          'a rabbit is found ground': [20, (after, [before]) => after[placed] && !before[placed]],
          'no ground is found for a rabbit': [40, (after, [before]) =>
            !after[placed] && !before[placed]],
          'a rabbit comes along a whole map': [5, (after, [before]) =>
            before[placed] && after[placed]
            && (Math.abs(after[0] - before[0]) > 100 || Math.abs(after[1] - before[1]) > 100)],
          'a rabbit left behind is found again': [3, (after, [before, ...rest]) =>
            before[placed] && drew([before, ...rest]) >= 3 && after[fear] === 0],
          'a rabbit left behind is lost': [3, (after, [before]) => before[placed] && !after[placed]],
          'a white hare is found': [3, (after, [before]) => after[white] && !before[white]],
          'a rabbit takes fright': [40, (after) => after[fear] > 1.5],
          'a rabbit begins a shuffle': [10, (after, args) =>
            drew(args) === 2 && after[fear] <= 0 && args[0][placed]],
          'a rabbit balks at ground it cannot cross': [10, (after, [before, , , , , draws]) =>
            draws.length === 0 && typeof after[turn] === 'number'
            && Math.abs(after[turn] - before[turn] - 1.3) < 1e-9],
          'a rabbit hops': [40, (after, [before]) => after[hop] > before[hop]],
          'a rabbit goes in': [3, (after, [before]) => before[visible] && !after[visible]],
          'a rabbit sits still': [10, (after, [before]) =>
            after[visible] && after[hop] === 0 && before[placed]],
        }),
        walks,
      },
    }
  },
}
