// @ts-check

import {
  createDustRise, DRY_ENOUGH, DUSTY, FOOTFALL, PUFF_COUNT, PUFF_LIFE, PUFF_OPACITY,
  PUFF_ROUGHNESS, RUNNING,
} from '../../../renderer/dust-rise.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { wrapCoord } from '../../../shared/wrap.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'

/** Seeds of the scripted runs. */
const SEED_RUNS = [1111, 1112, 1113]
const SEED_EVERY_PUFF = 1114

/** Frames in each scripted run, and the frame lengths it mixes, in seconds. */
const FRAMES = 420
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0]

/** What shows is recorded after one frame in this many, to keep the fixture small. */
const RECORD_EVERY = 3

/**
 * Ground run over: every dusty one (twice, so most of a run is over dust), some that
 * raise none, and names every object has.
 */
const TERRAINS = [
  ...Object.keys(DUSTY), ...Object.keys(DUSTY), 'grass', 'snow', '', 'constructor', '__proto__',
]

/**
 * Speeds, in meters a second: standing, a walk, the speed at which dust first rises and
 * a hair either side, a run and a gallop.
 */
const SPEEDS = [0, 4.5, RUNNING, 11.999999999999998, 12.000000000000002, 14, 19, 30, 16, 22]

/** How dry the ground is: wet, the line dust rises above and a hair either side, dry. */
const DRYNESS = [0, 0.5, DRY_ENOUGH, 0.6000000000000001, 0.5999999999999999, 0.8, 1, 0.9, 1]

/**
 * The ground the runs are over: a plane, as its height where east and south are 0, in
 * meters, and how much it rises each meter east and each meter south. A fixture cannot
 * hold a function, so the reader builds the same plane from these.
 */
const GROUND = [3.5, 0.03125, -0.015625]

/**
 * How far the made-up map runs before it repeats, east and south, in meters. The scripted
 * runs start 20 m short of its east seam and 31 m past its north one and are handed over
 * wrapped, so each crosses both seams with dust in the air.
 */
const MAP = Object.freeze({ width: 640, depth: 480 })

/** The way the wind blows in the runs: `DOWNWIND` of `renderer/weather/cloud-map.js`. */
const DOWNWIND = { x: 0.936, z: 0.351 }

/**
 * Frames whose length is not a length: one of each is played near the end of the run
 * that records every puff, so what a broken clock leaves behind is on record too.
 */
const BROKEN_CLOCK = [-0.25, 1e9, Infinity, NaN]

/**
 * @param {() => number} random - Source of floats in `[0, 1)`.
 * @param {unknown[]} list - What to pick from.
 * @returns {any} One of the list.
 */
const pick = (random, list) => list[Math.floor(random() * list.length)]

/**
 * Runs the dust through a script and records what shows.
 *
 * @param {number} seed - Seed of the script, and of the draws the rule takes.
 * @param {boolean} [everyPuff] - True to record every puff as `[x, y, z, radius, color]`, those
 *   that have thinned away as well, and to play the frames of `BROKEN_CLOCK`.
 * @returns {{ args: unknown[], result: unknown }} The script, and for each recorded frame
 *   the color raised and every puff in the air as `[index, x, y, z, radius, color]`.
 */
function run(seed, everyPuff = false) {
  const script = mulberry32(seed)
  const rise = createDustRise(
    (x, z) => GROUND[0] + GROUND[1] * x + GROUND[2] * z,
    DOWNWIND,
    MAP,
    mulberry32(seed + 1000),
  )
  const steps = []
  const shown = []
  let raisedTimes = 0
  let [x, z, terrain, speed, dry] = [619.5, 31.25, 'desert', 14, 1]
  let crossed = 0

  for (let frame = 0; frame < FRAMES; frame++) {
    // Whoever runs keeps to one ground, speed and weather for a while, then something
    // changes.
    if (script() < 0.15) {
      terrain = pick(script, TERRAINS)
    }

    if (script() < 0.2) {
      speed = pick(script, SPEEDS)
    }

    if (script() < 0.15) {
      dry = pick(script, DRYNESS)
    }

    const dt = everyPuff && frame >= FRAMES - 40 && frame % 10 === 0
      ? BROKEN_CLOCK[(frame - (FRAMES - 40)) / 10]
      : pick(script, FRAME_LENGTHS)

    const [east, south] = [x, z]

    x = wrapCoord(x + between(script, -0.2, 0.5), MAP.width)
    z = wrapCoord(z + between(script, -0.4, 0.1), MAP.depth)
    crossed += (Math.abs(x - east) > MAP.width / 2 ? 1 : 0)
      + (Math.abs(z - south) > MAP.depth / 2 ? 1 : 0)
    steps.push([dt, x, z, terrain, speed, dry])

    const now = rise(dt, x, z, terrain, speed, dry)

    raisedTimes += now.raised ? 1 : 0

    if (frame % RECORD_EVERY === 0 || now.raised) {
      shown.push([frame, now.raised, everyPuff
        ? now.puffs.map((puff) => [puff.x, puff.y, puff.z, puff.radius, puff.color])
        : now.puffs.flatMap((puff, index) =>
          (puff.radius > 0 ? [[index, puff.x, puff.y, puff.z, puff.radius, puff.color]] : []))])
    }
  }

  if (raisedTimes < 10) {
    throw new Error(`dust puffs: run ${seed} raises only ${raisedTimes} puffs, and it needs 10`)
  }

  if (crossed < 2) {
    throw new Error(`dust puffs: run ${seed} crosses a seam of the map ${crossed} times, not 2`)
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [seed + 1000, GROUND, [DOWNWIND.x, DOWNWIND.z], RECORD_EVERY, steps, [MAP.width, MAP.depth]],
    )),
    result: encodeValue(shown),
  }
}

/**
 * A long run over dust, so that more puffs rise than can be in the air at once and new
 * ones take the place of old.
 *
 * @returns {{ args: unknown[], result: unknown }} As `run` gives.
 */
function gallop() {
  const seed = 1115
  const rise = createDustRise(() => GROUND[0], DOWNWIND, MAP, mulberry32(seed))
  const steps = []
  const shown = []
  let raisedTimes = 0

  for (let frame = 0; frame < 150; frame++) {
    const step = /** @type {[number, number, number, string, number, number]} */ (
      [0.05, frame * 1.6, 0, 'road', 32, 1])
    const now = rise(...step)

    steps.push(step)
    raisedTimes += now.raised ? 1 : 0

    if (frame % RECORD_EVERY === 0 || now.raised) {
      shown.push([frame, now.raised, now.puffs.flatMap((puff, index) =>
        (puff.radius > 0 ? [[index, puff.x, puff.y, puff.z, puff.radius, puff.color]] : []))])
    }
  }

  if (raisedTimes <= PUFF_COUNT) {
    throw new Error(`dust puffs: the gallop raises ${raisedTimes} puffs, no more than fit`)
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [seed, [GROUND[0], 0, 0], [DOWNWIND.x, DOWNWIND.z], RECORD_EVERY, steps,
        [MAP.width, MAP.depth]],
    )),
    result: encodeValue(shown),
  }
}

/**
 * A run in which every frame covers exactly one footfall's distance: 24 meters a second
 * for a sixteenth of a second. A footfall is more than that distance, so a puff rises on
 * every second frame and not on every frame.
 *
 * @returns {{ args: unknown[], result: unknown }} As `run` gives.
 */
function onTheLine() {
  const seed = 1116
  const rise = createDustRise(() => GROUND[0], DOWNWIND, MAP, mulberry32(seed))
  const steps = []
  const shown = []
  let raisedTimes = 0

  for (let frame = 0; frame < 24; frame++) {
    const step = /** @type {[number, number, number, string, number, number]} */ (
      [FOOTFALL / 24, frame * FOOTFALL, 0, 'savanna', 24, 1])
    const now = rise(...step)

    steps.push(step)
    raisedTimes += now.raised ? 1 : 0
    shown.push([frame, now.raised, now.puffs.flatMap((puff, index) =>
      (puff.radius > 0 ? [[index, puff.x, puff.y, puff.z, puff.radius, puff.color]] : []))])
  }

  if (raisedTimes !== 12) {
    throw new Error(`dust puffs: on the line, ${raisedTimes} puffs rise in 24 frames, not 12`)
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [seed, [GROUND[0], 0, 0], [DOWNWIND.x, DOWNWIND.z], 1, steps, [MAP.width, MAP.depth]],
    )),
    result: encodeValue(shown),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/dust-rise.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        PUFF_COUNT, RUNNING, PUFF_LIFE, DUSTY, DRY_ENOUGH, FOOTFALL, PUFF_ROUGHNESS, PUFF_OPACITY,
      }),
      groups: {
        runs: [...SEED_RUNS.map((seed) => run(seed)), gallop(), onTheLine()],
        // The same, with every puff recorded: one that has thinned away is still handed
        // to whoever draws it, with no size.
        everyPuff: [run(SEED_EVERY_PUFF, true)],
      },
    }
  },
}
