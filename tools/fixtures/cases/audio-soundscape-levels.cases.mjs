// @ts-check

import {
  DEEP_LEVEL, FIRE_LEVEL, GUST_LEVEL, GUST_RATE, GUST_TUNE, GUST_TUNE_RISE, gustSwing,
  gustTune, layerLevels, LAYERS, MASTER_LEVEL, METER_SAMPLES, meterLevel, MUTE_EASE_SECONDS,
  PATTER_LEVEL, PATTER_ON_ROOF, RAIN_LEVEL, seaSwell, SHELTERED_SHARE, SURF_LEVEL,
  SWELL_DEPTH, SWELL_DRIFT_RATE, SWELL_MEAN, SWELL_RATE, weatherShare, WIND_CALM, WIND_LEVEL,
} from '../../../renderer/audio/soundscape-levels.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn moments, scenes, winds and stretches of sound. */
const SEED_SECONDS = 1251
const SEED_SCENES = 1252
const SEED_WINDS = 1253
const SEED_WAVES = 1254

/** Moments on the audio clock, in seconds: the start, a session's length, and the odd. */
const SECONDS = [0, -0, 1, 2 * Math.PI, 10.134, 600, 86400, 1e9, -3, NaN, Infinity]

/** Strengths of rain, wind, surf and fire a scene may have, 0–1 and outside it. */
const STRENGTHS = [0, 0.3, 1, -0, NaN]

/** Heights of the swell and shares of a gust, as `seaSwell` and `gustSwing` give them. */
const SWELLS = [0.2, 0.6, 1]
const SWINGS = [0, 0.5, 1]

/**
 * @param {Partial<import('../../../renderer/audio/soundscape.js').Scene>} parts - What
 *   differs from a calm, dry meadow at noon.
 * @returns {import('../../../renderer/audio/soundscape.js').Scene} The scene.
 */
const scene = (parts) => ({
  speed: 0, onFoot: true, surface: 'grass', rain: 0, wind: 0, surf: 0, underwater: false,
  sheltered: false, day: 1, life: 0.6, fire: 0, frogs: false, chorus: 0, ...parts,
})

/**
 * @param {number} seed - Seed of the samples.
 * @param {number} samples - How many.
 * @param {number} loudness - The largest a sample may be.
 * @returns {number[]} Samples as a `Float32Array` holds them.
 */
const wave = (seed, samples, loudness) => {
  const random = mulberry32(seed)

  return Array.from(Float32Array.from({ length: samples }, () => between(random, -1, 1) * loudness))
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/soundscape-levels.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        MASTER_LEVEL, MUTE_EASE_SECONDS, METER_SAMPLES, LAYERS, SHELTERED_SHARE, WIND_LEVEL,
        WIND_CALM, GUST_LEVEL, GUST_TUNE, GUST_TUNE_RISE, GUST_RATE, RAIN_LEVEL, PATTER_LEVEL,
        PATTER_ON_ROOF, SURF_LEVEL, SWELL_MEAN, SWELL_DEPTH, SWELL_RATE, SWELL_DRIFT_RATE,
        DEEP_LEVEL, FIRE_LEVEL,
      }),
      layerNames: encodeValue(Object.keys(LAYERS)),
      groups: {
        seaSwell: table(seaSwell, [
          ...SECONDS.map((seconds) => [seconds]),
          ...seeded(SEED_SECONDS, 300, (random) => [between(random, 0, 3600)]),
        ]),
        gustSwing: table(gustSwing, [
          ...SECONDS.map((seconds) => [seconds]),
          ...seeded(SEED_SECONDS + 1, 300, (random) => [between(random, 0, 3600)]),
        ]),
        weatherShare: table(weatherShare, cross([false, true], [false, true]).map(
          ([underwater, sheltered]) => [scene({ underwater, sheltered })])),
        layerLevels: covering('layerLevels', table(layerLevels, [
          ...cross(STRENGTHS, STRENGTHS, [false, true], [false, true]).map(
            ([rain, wind, underwater, sheltered]) =>
              [scene({ rain, wind, underwater, sheltered, surf: 1, fire: 0.5 }), 0.6, 0.5]),
          ...cross(STRENGTHS, STRENGTHS, [false, true], SWELLS, SWINGS).map(
            ([surf, fire, sheltered, swell, swing]) =>
              [scene({ surf, fire, sheltered, wind: 0.4, rain: 0.2 }), swell, swing]),
          ...cross([scene({ wind: 1, surf: 1 })], [NaN, 0, -0, 2], [NaN, 0, -0, 2]),
          ...seeded(SEED_SCENES, 300, (random) => [
            scene({
              rain: random(), wind: random(), surf: random() < 0.5 ? 1 : 0, fire: random(),
              underwater: random() < 0.15, sheltered: random() < 0.3,
            }),
            between(random, 0.2, 1), random(),
          ]),
        ]), {
          'the listener is under water': [60, (levels) => levels.deep === DEEP_LEVEL],
          'rain drums on the roof louder than it hisses': [20, (levels) =>
            levels.patter > levels.rain && levels.rain > 0],
          'the surf is heard': [100, (levels) => levels.surf > 0],
        }),
        gustTune: table(gustTune, [
          ...[0, 0.1, 0.6, 1, 1.5, ...EDGE_NUMBERS].map((wind) => [wind]),
          ...seeded(SEED_WINDS, 60, (random) => [random()]),
        ]),
        meterLevel: table(meterLevel, [
          [[]], [[0]], [[-0]], [[1]], [[-1]], [[0.25, -0.5]], [[NaN, 0.5]], [[Infinity]],
          [Array.from({ length: 2048 }, () => 0.25)],
          [wave(SEED_WAVES, 2048, 1)],
          [wave(SEED_WAVES + 1, 2048, 0.05)],
          [wave(SEED_WAVES + 2, 100, 0.7)],
        ]),
      },
    }
  },
}
