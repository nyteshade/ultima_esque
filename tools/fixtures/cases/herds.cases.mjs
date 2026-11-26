// @ts-check

import { stepAnimal } from '../../../renderer/wildlife/herd-animal.js'
import {
  createHerdRange, GRAZERS, HERD_RANGE, herdSquares, settleHerd,
} from '../../../renderer/wildlife/herd-range.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross } from '../inputs.mjs'
import { createRulesWorld } from '../rules-world.mjs'
import { table } from '../table.mjs'
import { catching } from '../thrown.mjs'

/** Seeds of the scripted days among one herd and of the scripted journeys. */
const SEEDS_HERD = [2301, 2302, 2303, 2304]
const SEEDS_JOURNEY = [2311, 2312, 2313]

/** Frames in each scripted day among a herd, and in each journey. */
const HERD_FRAMES = 1000
const JOURNEY_FRAMES = 400

/** A journey over the wide map begins with this many frames of a call on a herd. */
const CALLING = 150

/** A journey's herds are recorded after one frame in this many, to keep the file small. */
const RECORD_EVERY = 15

/**
 * Frame lengths, in seconds: the usual ones, none, a stall, which is taken as the longest
 * step, and one that is not a number, which is taken as none.
 */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0, 0.9, 1 / 60, NaN]

/**
 * Sides of the map, in tiles, the manifest is given: the made-up world's own, smaller
 * than a herd's square, so that it is one square; one that 32 tiles does not divide,
 * which is four squares of 30 across; and one fifteen squares of 32 across, which has
 * herds on every kind of ground. The grids stay the made-up world's each time, read
 * round and round.
 */
const MAP_SIDES = [24, 120, 480]

/**
 * Heights of the sea, in tiles, for the scripted days among a herd, one for each of
 * `SEEDS_HERD`: the made-up world's own, a sea risen over the low ground, the same again
 * and a sea fallen away, so that dry ground is measured from the sea and not from zero.
 */
const SEAS = [0, 0.12, 0, -0.2]

/** The side of the map, in tiles, the herds of the scripted days are settled on. */
const WIDE = 480

/** Squares each way from the map's first, for `settle`: on it, off it and far off. */
const SQUARES = [-7, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 9, 1000003]

/** Squares that are no square: these have no ground, and settling them is refused. */
const NO_SQUARES = [NaN, Infinity, -Infinity]

/** The nearest the avatar of a scripted day comes to an animal, in meters. */
const CLOSEST = 3

/** A step in which nothing happens to an animal is kept one time in this many. */
const QUIET_KEPT = 50

/** A step in which an animal bolts or balks is kept one time in this many. */
const BUSY_KEPT = 14

/** A step in which an animal only walks or rests is kept one time in this many. */
const PLAIN_KEPT = 30

/**
 * @param {import('../../../renderer/wildlife/herd-range.js').Animal} animal - An animal.
 * @returns {unknown[]} Everything about it, in a fixed order.
 */
function listed(animal) {
  return [
    animal.size, animal.x, animal.z, animal.goalX, animal.goalZ, animal.rest, animal.stride,
    animal.homeX, animal.homeZ, animal.alarm, animal.down, animal.heading, animal.neck,
    animal.walking, animal.y,
  ]
}

/**
 * @param {import('../../../renderer/wildlife/herd-range.js').Animal} animal - An animal.
 * @returns {unknown[]} What carries from frame to frame without leaning on a heading or
 *   on the ground under it.
 */
function carried(animal) {
  return [
    animal.x, animal.z, animal.goalX, animal.goalZ, animal.rest, animal.stride, animal.alarm,
    animal.down, animal.neck, animal.walking,
  ]
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/wildlife/herd-range.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const ts = world.manifest.tileSizeMeters
    const manifestOf = (/** @type {number} */ side, seaLevel = world.manifest.seaLevel) =>
      ({ ...world.manifest, widthTiles: side, heightTiles: side, seaLevel })
    const settle = (/** @type {number} */ side, /** @type {number} */ sx,
      /** @type {number} */ sy) => {
      const herd = settleHerd(manifestOf(side), sampler, sx, sy)

      return herd && { ground: herd.ground, animals: herd.animals.map(listed) }
    }
    // The squares of the wide map with a herd in them, for the scripted days.
    const across = Array.from({ length: WIDE / HERD_RANGE }, (_, square) => square)
    const homes = cross(across, across).filter(([sx, sy]) =>
      settleHerd(manifestOf(WIDE), sampler, /** @type {number} */ (sx), /** @type {number} */ (sy)))
    /** @type {{ args: unknown[], result: unknown }[]} */
    const steps = []

    /**
     * Scripts a day and a night among one herd and plays it animal by animal: the
     * avatar makes for the nearest animal, so that it bolts, and stands off now and then.
     *
     * @param {number} seed - Seed of the script and of the animals' own draws.
     * @param {number} at - Which of `homes` the herd lives in.
     */
    const among = (seed, at) => {
      const script = mulberry32(seed)
      const random = mulberry32(seed + 1000)
      const [sx, sy] = /** @type {number[]} */ (homes[(at * 7) % homes.length])
      const herd = /** @type {import('../../../renderer/wildlife/herd-range.js').Herd} */ (
        settleHerd(manifestOf(WIDE), sampler, sx, sy))
      const seaLevel = SEAS[at]
      let x = herd.animals[0].homeX + between(script, -40, 40)
      let z = herd.animals[0].homeZ + between(script, -40, 40)
      let day = 1
      let quiet = 0
      let plain = 0
      let busy = 0

      for (let frame = 0; frame < HERD_FRAMES; frame++) {
        const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]
        const near = [...herd.animals].sort((a, b) =>
          Math.hypot(a.x - x, a.z - z) - Math.hypot(b.x - x, b.z - z))[0]
        const away = Math.hypot(near.x - x, near.z - z)
        // Not right up to it: which way an animal bolts from someone standing on it is
        // anybody's guess, and a guess is nothing to hold a port to.
        const stride = script() < 0.7 ? Math.min(Math.max(away - CLOSEST, 0), 0.4) : 0

        x += (near.x - x) / away * stride
        z += (near.z - z) / away * stride
        day = script() < 0.01
          ? [0, 0.24999999999999997, 0.25, 1, NaN][Math.floor(script() * 5)]
          : day

        herd.animals.forEach((animal) => {
          const before = listed(animal)
          /** @type {number[]} */
          const draws = []

          stepAnimal(animal, dt, x, z, day, sampler, manifestOf(WIDE, seaLevel), () => {
            draws.push(random())

            return draws[draws.length - 1]
          })

          const after = listed(animal)
          const eventful = draws.length > 0 || after[9] > before[9] || after[5] === 0.01
            || (after[10] !== before[10])
          const moving = after[13] || after[5] !== before[5]

          quiet += eventful || moving ? 0 : 1
          plain += !eventful && moving ? 1 : 0

          const turning = after[10] !== before[10]

          busy += eventful && !turning && draws.length === 0 ? 1 : 0

          // Every step in which an animal draws is kept, half of those in which it is
          // lying down or getting up, and of the rest, some.
          const kept = draws.length > 0 || (turning
            ? frame % 2 === 0
            : eventful
              ? busy % BUSY_KEPT === 0
              : moving ? plain % PLAIN_KEPT === 0 : quiet % QUIET_KEPT === 0)

          if (kept) {
            steps.push({
              args: /** @type {unknown[]} */ (
                encodeValue([before, dt, x, z, day, draws, seaLevel])),
              result: encodeValue(after),
            })
          }
        })
      }
    }

    /**
     * Scripts a journey over the map and plays it to the herds as a whole: on foot from
     * square to square, and now and then a long way off at once.
     *
     * @param {number} seed - Seed of the script; the herds' own draws come of it plus
     *   one thousand.
     * @param {number} side - The side of the map the manifest is given, in tiles.
     * @returns {{ args: unknown[], result: unknown, squares: number, dropped: number,
     *   bolted: number, wrapped: number }}
     *   The seed of the draws, the map's side and `[dt, x, y, day]` for each frame;
     *   after each recorded frame every square kept as `[column, row, animals]`, oldest
     *   first, `animals` being `null` where no herd lives and otherwise each animal as
     *   `carried` gives it; how many squares were ever kept, how many were dropped, and
     *   in how many frames an animal was alarmed.
     */
    const journey = (seed, side) => {
      const script = mulberry32(seed)
      const range = createHerdRange(manifestOf(side), sampler, mulberry32(seed + 1000))
      const frames = []
      const recorded = []
      const seen = new Set()
      // From the middle of a square with a herd in it.
      const [sx, sy] = /** @type {number[]} */ (homes[seed % homes.length])
      const herd = side === WIDE ? settleHerd(manifestOf(side), sampler, sx, sy) : null
      const squares = herdSquares(manifestOf(side))
      let x = (sx + 0.5) * squares.width
      let y = (sy + 0.5) * squares.height
      let day = 1
      let kept = new Set()
      let bolted = 0
      let dropped = 0
      let wrapped = 0

      for (let frame = 0; frame < JOURNEY_FRAMES; frame++) {
        const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

        if (frame >= CALLING && script() < 0.015) {
          x += [-200, -70, 40, 64, 1e6][Math.floor(script() * 5)]
          y += [-64, 33, 70][Math.floor(script() * 3)]
        }

        // Now and then the same place is handed over a whole map or two away, as a
        // position that has been wrapped is: the herds kept come along.
        if (frame >= CALLING && script() < 0.03) {
          x += [-side, side, 0, 3 * side][Math.floor(script() * 4)]
          y += [0, 2 * side, -side][Math.floor(script() * 3)]
          wrapped += 1
        }

        if (herd && frame < CALLING) {
          // First a call on the herd of the square: up to its home, so that the animals
          // near by bolt from the avatar where it is, in meters.
          const toX = herd.animals[0].homeX / ts - x
          const toY = herd.animals[0].homeZ / ts - y
          const away = Math.hypot(toX, toY)
          const stride = Math.min(Math.max(away - CLOSEST / ts, 0), 0.15)

          x += toX / away * stride
          y += toY / away * stride
        }
        else {
          x += between(script, -0.2, 1.2)
          y += between(script, -1.2, 0.2)
        }

        day = frame >= CALLING && script() < 0.02 ? [0, 0.2, 1][Math.floor(script() * 3)] : day
        frames.push([dt, x, y, day])

        const herds = range(dt, x, y, day)

        bolted += [...herds.values()].some((kept) => kept?.animals.some((animal) =>
          animal.alarm > 0))
          ? 1
          : 0

        dropped += [...kept].filter((key) => !herds.has(key)).length
        kept = new Set(herds.keys())
        kept.forEach((key) => seen.add(key))

        if (frame % RECORD_EVERY === 0) {
          recorded.push([...herds].map(([key, herd]) =>
            [...key.split(',').map(Number), herd && herd.animals.map(carried)]))
        }
      }

      return {
        args: /** @type {unknown[]} */ (encodeValue([seed + 1000, side, frames, RECORD_EVERY])),
        result: encodeValue(recorded),
        squares: seen.size,
        dropped,
        bolted,
        wrapped,
      }
    }

    SEEDS_HERD.forEach(among)

    const journeys = SEEDS_JOURNEY.map((seed, at) => journey(seed, MAP_SIDES[2 - at]))

    for (const [at, { squares, dropped, bolted, wrapped }] of journeys.entries()) {
      if (squares < 30 || dropped < 20 || (at === 0 && bolted < 30) || wrapped < 3) {
        throw new Error(`herds: journey ${at} keeps ${squares} squares, drops ${
          dropped}, has an animal alarmed in ${bolted} frames and is handed over a map away ${
          wrapped} times`)
      }
    }

    // What a step did, read from an animal before and after: see `listed` for the order.
    const rest = 5
    const alarm = 9
    const down = 10
    const walking = 13

    return {
      constants: encodeValue({
        HERD_RANGE,
        // Each kind as a list, with the looks a kind does not name spelled out as absent.
        GRAZERS: Object.entries(GRAZERS).map(([ground, kind]) => {
          const { coat, belly, size, horns, antlers = false, hump = false } =
            /** @type {any} */ (kind)

          return [ground, coat, belly, size, horns, antlers, hump]
        }),
      }),
      groups: {
        settle: covering('settle', table(catching(settle), [
          ...cross([MAP_SIDES[0]], [-1, 0, 1, 5], [-1, 0, 2]),
          // A map the squares do not divide but are fitted to, and one Meridian's size.
          ...cross([100, 512], [-1, 0, 1, 2, 3, 4, 16], [-3, 0, 1, 2, 3, 15]),
          ...cross([MAP_SIDES[1]], SQUARES, SQUARES),
          // Every square of the wide map, a ring of them off each of its edges, and a few
          // a long way off, which are the same squares again.
          ...cross([WIDE], [-2, -1, ...across, 15, 16], [-2, -1, ...across, 15, 16]),
          ...cross([WIDE], [-7, 1000003], [-4, 9, 1000003]),
          ...cross([MAP_SIDES[0]], NO_SQUARES, [0]),
          ...cross([MAP_SIDES[1]], [0], NO_SQUARES),
        ]), {
          'a herd lives in the square': [50, (herd) => herd !== null && 'animals' in herd],
          'no herd lives in the square': [60, (herd) => herd === null],
          'the square has no ground': [6, (herd) => herd !== null && 'throws' in herd],
          ...Object.fromEntries(Object.keys(GRAZERS).map((ground) =>
            [`a herd lives on ${ground}`, [1,
              (/** @type {any} */ herd) => herd?.ground === `str:${ground}`]])),
        }),
        steps: covering('steps', steps, {
          'an animal bolts': [40, (after) => after[alarm] > 2.4 - 0.9],
          'an animal walks': [100, (after) => after[walking]],
          'an animal balks at water or a wall': [10, (after) => after[rest] === 0.01],
          'an animal picks somewhere new to graze': [40, (after, args) => args[5].length === 4],
          'an animal grazes': [40, (after, [before]) => after[rest] < before[rest]],
          'an animal lies down': [40, (after, [before]) => after[down] > before[down]],
          'an animal gets up': [20, (after, [before]) => after[down] < before[down]],
          'an animal lies still through the night': [10, (after, [before]) =>
            after[down] === 1 && before[down] === 1],
        }),
        journeys: journeys.map(({ args, result }) => ({ args, result })),
      },
    }
  },
}
