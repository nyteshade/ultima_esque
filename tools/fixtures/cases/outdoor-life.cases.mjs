// @ts-check

import { frameLength, LONGEST_STEP } from '../../../renderer/frame-step.js'
import {
  BAT_COUNTRY, BATS_OVERHEAD, batsOut, breathEffort, breathShows, createFishRises,
  createRainRings, dustDryness, fishCanRise, HEAD_ABOVE_FEET, insectCountry, insectsCalm,
  leafCountry, MOUTH_ABOVE_FOCUS, onFoot, rabbitsOut, RISE_RINGS, runnerSpeed, WAKE_SIZE,
} from '../../../renderer/outdoor-life-rule.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { createRulesWorld, TERRAIN_IDS } from '../rules-world.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn inputs and of the scripted hours. */
const SEED_OUT = 2101
const SEEDS_RISES = [2102, 2103, 2107]
const SEEDS_RAIN = [2104, 2105]
const SEED_INSTANT = 2108

/** Frames of the longest step, in a still dusk, that a fish's first wait lasts exactly. */
const INSTANT_FRAMES = 24

/**
 * Frames in each scripted hour of rain, and in each of rising fish, who wait some seconds
 * between rises while a frame is never taken to last longer than a tenth of one.
 */
const FRAMES = 800
const RISE_FRAMES = 4800

/**
 * Frame lengths an hour mixes, in seconds: the usual ones, none, a stall, which is taken
 * as the longest step, and two that are no length, which are taken as none.
 */
const FRAME_LENGTHS = [1 / 120, 1 / 60, 1 / 60, 1 / 30, 0.1, 0.1, 0, 1.5, NaN, Infinity]

/**
 * How hard it falls in an hour of rain: not at all, a drizzle, a shower, the hardest
 * rain, and what no weather gives: more than the hardest, endlessly hard, less than
 * nothing and not a number. The first is taken as the hardest and the rest as none.
 */
const FALLS = [0, 0.01, 0.3, 1, 1, 1, 1.5, Infinity, -1, NaN]

/**
 * How much daylight there is: none, full, the line each creature turns at with a hair
 * either side (a third for rabbits, 0.22 and 0.42 for bats), and what the sky never gives.
 */
const DAYLIGHT = [
  0, -0, 0.21999999999999997, 0.22, 0.22000000000000003, 0.3333333333333333, 0.33333333333333337,
  0.41999999999999993, 0.42, 0.42000000000000004, 0.7, 1, 1.5, -0.2, NaN,
]

/** How hard it falls or blows. */
const SHARES = [0, -0, 0.3, 1, 1.5, NaN]

/** Country no terrain of the catalog names, and the empty name the avatar has under water. */
const NO_COUNTRY = ['', 'Grass', 'constructor']

const EITHER = [true, false]

/** Speeds, in tiles per second: still, walking, the speed of full effort and its sides. */
const SPEEDS = [0, -0, 0.4, 2.9999999999999996, 3, 3.0000000000000004, 7, -1, NaN, Infinity]

/** Heights about the sea, in meters, for where a fish can rise. */
const HEIGHTS = [-3, -0.5000000000000001, -0.5, -0.49999999999999994, -0.1, 0, -0, 0.3, NaN]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/outdoor-life-rule.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const ts = world.manifest.tileSizeMeters
    const groundAt = (/** @type {number} */ x, /** @type {number} */ z) =>
      sampler.heightAt(x / ts, z / ts) * ts
    const sea = world.manifest.seaLevel * ts

    /**
     * Plays frames to the rising fish.
     *
     * @param {number} seed - Seed the fish's own draws were made from.
     * @param {ReturnType<typeof createFishRises>} fish - The fish.
     * @param {number[][]} frames - `[dt, x, z, day, wind]` for each frame.
     * @returns {{ args: unknown[], result: unknown, rises: number }} As `rises` gives.
     */
    const playRises = (seed, fish, frames) => {
      const tried = frames.map(([dt, fx, fz, light, blow]) => {
        const rise = fish(dt, fx, fz, light, blow)

        return rise && [rise.x, rise.z]
      })

      return {
        args: /** @type {unknown[]} */ (encodeValue([seed, frames])),
        result: encodeValue(tried),
        rises: tried.filter(Boolean).length,
      }
    }

    /**
     * Scripts an hour by the water and plays it to the rising fish.
     *
     * @param {number} seed - Seed of the script and, plus one, of the fish's own draws.
     * @returns {{ args: unknown[], result: unknown, rises: number }} The seed of the
     *   draws and `[dt, x, z, day, wind]` for each frame; after each frame the place a
     *   fish tries to rise at as `[x, z]`, or `null`; and how many rose.
     */
    const rises = (seed) => {
      const script = mulberry32(seed)
      const fish = createFishRises(mulberry32(seed + 1000))
      let x = between(script, -300, 300)
      let z = between(script, -300, 300)
      let day = 0
      let wind = 0
      const frames = Array.from({ length: RISE_FRAMES }, () => {
        const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

        x += between(script, -0.5, 0.5)
        z += between(script, -0.5, 0.5)
        day = script() < 0.03 ? [0, 0.3, 1, 1.4, 1.5][Math.floor(script() * 5)] : day
        wind = script() < 0.03 ? [0, 0.5, 1, 1.5][Math.floor(script() * 4)] : wind

        return [dt, x, z, day, wind]
      })

      return playRises(seed + 1000, fish, frames)
    }

    /**
     * Scripts an hour of weather over the made-up world and plays it to the rain.
     *
     * @param {number} seed - Seed of the script and, plus one thousand, of the rain's own
     *   draws.
     * @returns {{ args: unknown[], result: unknown, rings: number, dry: number }} The
     *   seed of the draws and `[dt, x, z, fall, freezing]` for each frame; after each
     *   frame the rings its drops start as `[x, z, size]`; how many rings there were and
     *   in how many frames drops fell and none of them on water.
     */
    const rain = (seed) => {
      const script = mulberry32(seed)
      const drops = createRainRings(mulberry32(seed + 1000))
      // By the made-up world's deepest water, where some drops fall on sea and some on land.
      let x = 17.5
      let z = 0
      let fall = 1
      let freezing = false
      const frames = Array.from({ length: FRAMES }, () => {
        const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

        x += between(script, -0.2, 0.6)
        z += between(script, -0.6, 0.2)
        fall = script() < 0.04 ? FALLS[Math.floor(script() * FALLS.length)] : fall
        freezing = script() < 0.02 ? !freezing : freezing

        return [dt, x, z, fall, freezing]
      })
      let dry = 0
      const pocked = frames.map(([dt, rx, rz, falling, frozen]) => {
        const rings = drops(
          /** @type {number} */ (dt), /** @type {number} */ (rx), /** @type {number} */ (rz),
          /** @type {number} */ (falling), /** @type {boolean} */ (frozen), groundAt, sea,
        )

        dry += rings.length === 0 && !frozen
          && frameLength(/** @type {number} */ (dt)) * 60 * /** @type {number} */ (falling) >= 1
          ? 1
          : 0

        return rings.map((ring) => [ring.x, ring.z, ring.size])
      })

      return {
        args: /** @type {unknown[]} */ (encodeValue([seed + 1000, frames])),
        result: encodeValue(pocked),
        rings: pocked.reduce((sum, rings) => sum + rings.length, 0),
        dry,
      }
    }

    const risen = SEEDS_RISES.map(rises)
    // The first wait is three seconds of a still midday, and these twenty-four frames of
    // the longest step are exactly that long in a still dusk (each takes an eighth of a
    // second off the wait, and no rounding comes into it): the fish rises on the instant
    // the wait is over, in the last of them, not in the frame after.
    const onTheInstant = playRises(SEED_INSTANT, createFishRises(mulberry32(SEED_INSTANT)), [
      ...Array.from({ length: INSTANT_FRAMES }, () => [LONGEST_STEP, 4, 5, 0.15, 0]),
      [0, 4, 5, 0.15, 0], [LONGEST_STEP, 4, 5, 0.15, 0],
    ])

    if (onTheInstant.rises !== 1
      || /** @type {unknown[]} */ (onTheInstant.result)[INSTANT_FRAMES - 1] === null) {
      throw new Error('outdoor life: no fish rises on the instant its wait is over')
    }
    const rained = SEEDS_RAIN.map(rain)

    const thin = risen.some((run) => run.rises < 5)
      || rained.some((run) => run.rings < 300 || run.dry < 3)

    if (thin) {
      throw new Error(`outdoor life: ${risen.map((run) => run.rises)} rises, ${
        rained.map((run) => run.rings)} rings and ${rained.map((run) => run.dry)} dry frames`)
    }

    return {
      constants: encodeValue({
        BAT_COUNTRY: [...BAT_COUNTRY], BATS_OVERHEAD, MOUTH_ABOVE_FOCUS, HEAD_ABOVE_FEET,
        WAKE_SIZE, RISE_RINGS: [...RISE_RINGS],
      }),
      groups: {
        rabbitsOut: table(rabbitsOut, [
          ...cross(DAYLIGHT, SHARES, EITHER),
          ...seeded(SEED_OUT, 60, (random) => [random(), random(), random() < 0.5]),
        ]),
        batsOut: covering('batsOut', table(batsOut, [
          ...cross(DAYLIGHT, SHARES, ['grass'], [false], [false]),
          ...cross([0, 0.3, 1], [0, 0.4], [...TERRAIN_IDS, ...NO_COUNTRY], EITHER, EITHER),
          ...seeded(SEED_OUT + 1, 60, (random) => [random() * 0.5, random(), 'road', false, false]),
        ]), {
          'the bats are all out': [10, (out) => out === 1],
          'the bats are coming out': [20, (out) => out > 0 && out < 1],
          'it is too light for bats': [10, (out) => out < 0],
          'bats keep off bare country': [20, (out, [day, , terrain, freezing, underwater]) =>
            out === 0 && day === 0 && !freezing && !underwater
            && !BAT_COUNTRY.includes(terrain.slice(4))],
        }),
        insectsCalm: table(insectsCalm, [
          ...cross(SHARES, SHARES),
          ...seeded(SEED_OUT + 2, 40, (random) => [random(), random()]),
        ]),
        insectCountry: table(insectCountry, cross(['grass', '', 'snow'], EITHER)),
        leafCountry: table(leafCountry, cross(['forest', '', 'snow'], EITHER, EITHER)),
        onFoot: table(onFoot, cross(EITHER, EITHER)),
        breathShows: table(breathShows, cross(EITHER, EITHER, EITHER)),
        breathEffort: table(breathEffort, [
          ...SPEEDS.map((speed) => [speed]),
          ...EDGE_NUMBERS.map((speed) => [speed]),
        ]),
        runnerSpeed: table(runnerSpeed, cross(SPEEDS, [10, 4, 0, NaN], EITHER, EITHER)),
        dustDryness: table(dustDryness, cross(SHARES, EITHER)),
        fishCanRise: covering('fishCanRise', table(fishCanRise, [
          ...cross(HEIGHTS, HEIGHTS, [0]),
          ...cross([-2.5, -1.9, 1], [-2.5, -1.4, -1.5], [-1.4, 2, NaN]),
        ]), {
          'a fish can rise': [10, (can) => can],
          'the water is too shallow': [10, (can, [ground, footing, level]) =>
            !can && footing < level && ground >= level - 0.5],
          'ice covers the water': [6, (can, [ground, footing, level]) =>
            !can && ground < level - 0.5 && footing >= level],
        }),
        fishRises: [...risen, onTheInstant].map(({ args, result }) => ({ args, result })),
        rainRings: rained.map(({ args, result }) => ({ args, result })),
      },
    }
  },
}
