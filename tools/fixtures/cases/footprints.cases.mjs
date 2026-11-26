// @ts-check

import {
  createFootprintTrail, FOOT_APART, NOT_A_STEP, PRINT_ACROSS, PRINT_ALONG, PRINT_COLOR,
  PRINT_DISC, PRINT_DISC_SIDES, PRINT_LIFT, PRINT_OPACITY, PRINTS, SOFT, STRIDE,
} from '../../../renderer/footprint-trail.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'

/** Seeds of the scripted walks, and how many calls each makes. */
const SEED_WALKS = [1121, 1122, 1123]
const SEED_WRAPPED = 1124

/**
 * How far the made-up map runs before it repeats, east and south, in meters: small, so a
 * walk of a few hundred meters handed over wrapped crosses its seams.
 */
const MAP = Object.freeze({ width: 64, depth: 48 })
const CALLS = 500

/** Ground walked over: every soft one, some that take no print, and names every object has. */
const TERRAINS = [...SOFT, ...SOFT, 'grass', 'road', '', 'constructor']

/** A place far from anywhere a walk goes, in meters: going there and back starts a trail. */
const ELSEWHERE = 100

/** The largest double below a stride, and the smallest above one and above `NOT_A_STEP`. */
const UNDER_A_STRIDE = 0.7499999999999999
const OVER_A_STRIDE = 0.7500000000000001
const OVER_NOT_A_STEP = 5.000000000000001

/**
 * Plays calls through a new trail.
 *
 * @param {[number, number, string, boolean][]} calls - Each call: the avatar's place in
 *   meters east and south, the terrain underfoot and whether it is on foot.
 * @returns {{ args: unknown[], result: unknown }} The calls and what each left: a print
 *   as `[slot, x, z, turn, count]`, or `null`.
 */
function played(calls) {
  const trail = createFootprintTrail(MAP)

  return {
    args: /** @type {unknown[]} */ (encodeValue([calls, [MAP.width, MAP.depth]])),
    result: encodeValue(calls.map((call) => {
      const print = trail(...call)

      return print && [print.slot, print.x, print.z, print.turn, print.count]
    })),
  }
}

/**
 * A walk that wanders, changes ground, takes to the air now and then and is sometimes
 * put down somewhere else.
 *
 * @param {number} seed - Seed of the walk.
 * @param {boolean} [wrapped] - True to hand each place over wrapped onto the map.
 * @returns {{ args: unknown[], result: unknown }} As `played` gives.
 */
function walk(seed, wrapped = false) {
  const random = mulberry32(seed)
  /** @type {[number, number, string, boolean][]} */
  const calls = []
  let [x, z, heading, terrain, walking] = [-3.5, 7.25, 0.4, 'snow', true]

  for (let call = 0; call < CALLS; call++) {
    if (random() < 0.05) {
      terrain = TERRAINS[Math.floor(random() * TERRAINS.length)]
    }

    if (random() < 0.04) {
      walking = !walking
    }

    if (random() < 0.02) {
      // Put down somewhere else: through a door, or by a waystone.
      x += between(random, -300, 300)
      z += between(random, -300, 300)
    }

    heading += between(random, -0.6, 0.6)

    const step = between(random, 0, 0.9)

    x += Math.sin(heading) * step
    z += Math.cos(heading) * step
    calls.push(wrapped
      ? [wrapCoord(x, MAP.width), wrapCoord(z, MAP.depth), terrain, walking]
      : [x, z, terrain, walking])
  }

  return played(calls)
}

/**
 * Calls that sit on each line the rule draws. Going `ELSEWHERE` and back to the start
 * sets where the last print was to exactly the start, so the next distance is exact.
 */
const EDGES = /** @type {[number, number, string, boolean][]} */ ([
  [0, 0, 'snow', true],
  // A hair under a stride leaves nothing and is not counted from; a stride leaves a print.
  [UNDER_A_STRIDE, 0, 'snow', true],
  [STRIDE, 0, 'snow', true],
  [STRIDE, OVER_A_STRIDE, 'snow', true],
  // Exactly `NOT_A_STEP` is still a step, and a hair over is not.
  [ELSEWHERE, ELSEWHERE, 'snow', true], [0, 0, 'snow', true],
  [NOT_A_STEP, 0, 'snow', true],
  [ELSEWHERE, ELSEWHERE, 'snow', true], [0, 0, 'snow', true],
  [0, -OVER_NOT_A_STEP, 'snow', true],
  [0, -OVER_NOT_A_STEP - 1, 'snow', true],
  // Every way a foot can point: each axis, each diagonal, and signed zeros.
  [1, -OVER_NOT_A_STEP - 1, 'desert', true], [0, -OVER_NOT_A_STEP - 1, 'desert', true],
  [0, -OVER_NOT_A_STEP - 2, 'desert', true], [1, -OVER_NOT_A_STEP - 1, 'desert', true],
  [0, -OVER_NOT_A_STEP - 2, 'tundra', true], [-1, -OVER_NOT_A_STEP - 3, 'tundra', true],
  [-0, -0, 'tundra', true], [-0, 1, 'tundra', true], [0, -0, 'tundra', true],
  // Not on foot, and on ground that takes no print: the stride is counted, no print left.
  [1, 0, 'snow', false], [2, 0, 'grass', true], [3, 0, 'Snow', true], [4, 0, '', true],
  [5, 0, 'snow', true],
  // Places that are nowhere start the trail again, and so does coming back from one.
  [NaN, 0, 'snow', true], [6, 0, 'snow', true], [7, 0, 'snow', true],
  [7, NaN, 'snow', true], [7, 1, 'snow', true],
  [Infinity, 1, 'snow', true], [Infinity, 1, 'snow', true], [7, 2, 'snow', true],
  [7, -Infinity, 'snow', true], [7, 3, 'snow', true], [7, 4, 'snow', true],
  // Far from the start of the map, where a stride is a few of the doubles there are.
  [1e15, 1e15, 'snow', true], [1e15 + 1, 1e15, 'snow', true], [1e15 + 1, 1e15 - 1, 'snow', true],
  [1e15 + 1.75, 1e15 - 1, 'snow', true],
])

/**
 * A straight trail longer than the prints kept, so that new prints take the place of old.
 *
 * @returns {{ args: unknown[], result: unknown }} As `played` gives.
 */
function longTrail() {
  return played(Array.from({ length: PRINTS * 2 + 12 }, (_, step) =>
    /** @type {[number, number, string, boolean]} */ ([step * 0.5, step * -0.7, 'desert', true])))
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/footprint-trail.js',
  tracked: true,
  build() {
    // The last walk is handed over wrapped, so its trail crosses the seams of the map.
    const walks = [...SEED_WALKS.map((seed) => walk(seed)), walk(SEED_WRAPPED, true)]
    const edges = played(EDGES)
    const long = longTrail()
    const left = (/** @type {{ result: unknown }} */ run) =>
      /** @type {unknown[]} */ (run.result).filter((print) => print !== null)
    const few = walks.findIndex((run) => left(run).length < 40)

    if (few >= 0) {
      throw new Error(`footprints: walk ${few} leaves only ${left(walks[few]).length} prints`)
    }

    if (left(edges).length < 15 || left(edges).length > EDGES.length - 15) {
      throw new Error(`footprints: ${left(edges).length} of the edge calls leave a print`)
    }

    const longLeft = /** @type {number[][]} */ (left(long))

    if (longLeft.at(-1)?.[4] !== PRINTS || longLeft.length <= PRINTS) {
      throw new Error('footprints: the long trail does not fill every print and start over')
    }

    return {
      constants: encodeValue({
        PRINTS, STRIDE, SOFT, NOT_A_STEP, FOOT_APART, PRINT_LIFT, PRINT_DISC, PRINT_DISC_SIDES,
        PRINT_ACROSS, PRINT_ALONG, PRINT_COLOR, PRINT_OPACITY,
      }),
      groups: { walks, edges: [edges], longTrail: [long] },
    }
  },
}
