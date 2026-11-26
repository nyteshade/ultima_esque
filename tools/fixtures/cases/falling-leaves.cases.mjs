// @ts-check

import {
  createLeafFall, LEAF_AWAY, LEAF_COUNT, LEAF_REACH, LEAF_ROUGHNESS, LEAF_SHADES, LEAF_SIZE,
  WOODED,
} from '../../../renderer/leaf-fall.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'

/** Seeds of the scripted walks. */
const SEED_RUNS = [1131, 1132, 1133]
const SEED_EVERY_LEAF = 1134
const SEED_STILL = 1135

/** Frames in each scripted walk, and the frame lengths it mixes, in seconds. */
const FRAMES = 900
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0]

/** What shows is recorded after one frame in this many, to keep the fixture small. */
const RECORD_EVERY = 30

/** Country walked through: every wooded one, some with no trees, and none at all. */
const TERRAINS = [...WOODED, ...WOODED, 'grass', 'desert', '', 'Forest']

/** How hard the wind blows: still, a breeze, a gale, and beyond what is asked. */
const WINDS = [0, 0.15, 0.5, 1, 1.4]

/**
 * The ground the walks are over: a plane, as its height where east and south are 0, in
 * meters, and how much it rises each meter east and each meter south. A fixture cannot
 * hold a function, so the reader builds the same plane from these.
 */
const GROUND = [12.5, 0.0625, -0.03125]

/**
 * How far the made-up map runs before it repeats, east and south, in meters. The walks
 * start 15 m short of its east seam and 12 m past its north one and are handed over
 * wrapped, so each crosses both seams with leaves in the air.
 */
const MAP = Object.freeze({ width: 640, depth: 480 })

/** The way the wind blows in the walks: `DOWNWIND` of `renderer/weather/cloud-map.js`. */
const DOWNWIND = { x: 0.936, z: 0.351 }

/**
 * Frames whose length is not a length: one of each is played near the end of the walk
 * that records every leaf, so what a broken clock leaves behind is on record too.
 */
const BROKEN_CLOCK = [-0.25, 40, Infinity, NaN]

/**
 * @param {() => number} random - Source of floats in `[0, 1)`.
 * @param {unknown[]} list - What to pick from.
 * @returns {any} One of the list.
 */
const pick = (random, list) => list[Math.floor(random() * list.length)]

/**
 * Walks through a script and records the leaves.
 *
 * @param {number} seed - Seed of the script, and of the draws the rule takes.
 * @param {object} [how] - How the walk goes.
 * @param {boolean} [how.everyLeaf] - True to record every leaf as
 *   `[x, y, z, pitch, yaw, roll]`, those away as well, and to play `BROKEN_CLOCK`.
 * @param {string} [how.terrain] - Country to stay in for the whole walk.
 * @param {number} [how.wind] - Wind to keep for the whole walk.
 * @returns {{ args: unknown[], result: unknown, seen: number, lying: number,
 *   crossed: number }} The script,
 *   for each recorded frame every leaf in sight as `[index, x, y, z, pitch, yaw, roll]`,
 *   the most leaves in sight at once, how many recorded leaves lay on the ground and how
 *   many times the walk crossed a seam of the map.
 */
function run(seed, { everyLeaf = false, terrain: staysIn, wind: keeps } = {}) {
  const script = mulberry32(seed)
  const fall = createLeafFall(
    (x, z) => GROUND[0] + GROUND[1] * x + GROUND[2] * z,
    DOWNWIND,
    MAP,
    mulberry32(seed + 1000),
  )
  const steps = []
  const shown = []
  let seen = 0
  let lying = 0
  let [x, z, terrain, wind] = [625.5, 12.25, staysIn ?? 'forest', keeps ?? 0.5]
  let crossed = 0

  for (let frame = 0; frame < FRAMES; frame++) {
    if (staysIn === undefined && script() < 0.01) {
      terrain = pick(script, TERRAINS)
    }

    if (keeps === undefined && script() < 0.02) {
      wind = pick(script, WINDS)
    }

    const dt = everyLeaf && frame >= FRAMES - 60 && frame % 15 === 0
      ? BROKEN_CLOCK[(frame - (FRAMES - 60)) / 15]
      : pick(script, FRAME_LENGTHS)

    const [east, south] = [x, z]

    x = wrapCoord(x + between(script, -0.05, 0.12), MAP.width)
    z = wrapCoord(z + between(script, -0.1, 0.04), MAP.depth)
    crossed += (Math.abs(x - east) > MAP.width / 2 ? 1 : 0)
      + (Math.abs(z - south) > MAP.depth / 2 ? 1 : 0)
    steps.push([dt, x, z, terrain, wind])

    const now = fall(dt, x, z, terrain, wind)
    const inSight = now.filter((leaf) => leaf.y !== LEAF_AWAY)

    seen = Math.max(seen, inSight.length)

    if (frame % RECORD_EVERY === 0) {
      lying += inSight.filter((leaf) => leaf.pitch === -Math.PI / 2).length
      shown.push(everyLeaf
        ? now.map((leaf) => [leaf.x, leaf.y, leaf.z, leaf.pitch, leaf.yaw, leaf.roll])
        : now.flatMap((leaf, index) => (leaf.y === LEAF_AWAY
          ? []
          : [[index, leaf.x, leaf.y, leaf.z, leaf.pitch, leaf.yaw, leaf.roll]])))
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [seed + 1000, GROUND, [DOWNWIND.x, DOWNWIND.z], RECORD_EVERY, steps, [MAP.width, MAP.depth]],
    )),
    result: encodeValue(shown),
    seen,
    lying,
    crossed,
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/leaf-fall.js',
  tracked: true,
  build() {
    const walks = SEED_RUNS.map((seed) => run(seed))
    const gale = run(SEED_STILL + 1, { terrain: 'jungle', wind: 1 })
    const still = run(SEED_STILL, { terrain: 'taiga', wind: 0 })
    const open = run(SEED_STILL + 2, { terrain: 'grass', wind: 1 })
    const everyLeaf = run(SEED_EVERY_LEAF, { everyLeaf: true })
    const cases = (/** @type {ReturnType<typeof run>[]} */ ...runs) =>
      runs.map(({ args, result }) => ({ args, result }))

    if (gale.seen !== LEAF_COUNT || gale.lying < 30) {
      throw new Error(`falling leaves: the gale shows ${gale.seen} leaves, ${gale.lying} lying`)
    }

    // In still air the last leaf lets go after 35 * 0.4 / 0.25 = 56 seconds, longer than
    // the walk: fewer are in sight than in the gale.
    if (still.seen === 0 || still.seen >= gale.seen) {
      throw new Error(`falling leaves: still air shows ${still.seen} leaves`)
    }

    if (open.seen !== 0) {
      throw new Error(`falling leaves: ${open.seen} leaves fall over open country`)
    }

    if ([...walks, gale, everyLeaf].some((walk) => walk.crossed < 2)) {
      throw new Error('falling leaves: a walk does not cross both seams of the map')
    }

    if (walks.some((walk) => walk.seen < 5 || walk.lying < 5)) {
      throw new Error('falling leaves: a walk shows too few leaves falling or lying')
    }

    return {
      constants: encodeValue({
        LEAF_COUNT, LEAF_REACH, WOODED, LEAF_SHADES, LEAF_SIZE, LEAF_ROUGHNESS, LEAF_AWAY,
      }),
      groups: {
        walks: cases(...walks),
        // One country and one wind throughout: a gale in the jungle, still air in the
        // taiga, and a gale over grass, where no leaf falls.
        steady: cases(gale, still, open),
        // With every leaf recorded: one that is away is still handed to whoever draws it.
        everyLeaf: cases(everyLeaf),
      },
    }
  },
}
