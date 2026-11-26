// @ts-check

import {
  BURST_END_LEVEL, BURST_Q, BURST_START_RANGE, BURST_TAIL_SECONDS, BURST_TUNE,
  BURST_TUNE_RANGE, burstPlan, fillNoise, LAYER_EASE_SECONDS, LAYER_Q, LAYER_RATE,
  LAYER_RATE_RANGE, layerPlan, NOISE_SECONDS, noiseLength, SAMPLE_SPAN,
} from '../../../renderer/audio/noise-plan.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { drawLists, EDGE_DRAWS, scriptedDraws } from '../scripted-draws.mjs'
import { table } from '../table.mjs'

/** Seeds for the draws of the layers and of the bursts. */
const SEED_LAYERS = 1201
const SEED_BURSTS = 1202

/** Sample rates audio devices run at, and ones none does, for which the rule still answers. */
const SAMPLE_RATES = [44100, 48000, 22050, 96000, 8000, 300, 1, 0.5, ...EDGE_NUMBERS]

/**
 * Buffers of noise that are filled, as `[seed, samples]`: none, one, a few, and enough
 * that a source drawing out of step would show.
 */
const BUFFERS = [[1, 0], [1, 1], [2, 1], [1, 2], [7, 16], [1211, 257], [1212, 1200], [0, 64]]

/** The three filter shapes the soundscape uses. */
const FILTERS = ['lowpass', 'highpass', 'bandpass']

/** Filter frequencies, in hertz, and sharpnesses; `undefined` is none given. */
const FREQUENCIES = [380, 5200, 160, 0, -0, NaN, Infinity]
const QS = [undefined, 0.4, 1.2, 3, 0, NaN]

/** Loudnesses and lengths, in seconds, of bursts. */
const LEVELS = [0.18, 0.36, 0, 1, NaN]
const LENGTHS = [0.03, 0.12, 0.3, 0, Infinity]

/**
 * @param {number} seed - Seed of the noise.
 * @param {number} samples - How many samples to fill.
 * @returns {{ samples: Float32Array, next: number }} The filled buffer and the draw
 *   that follows the last one it took.
 */
function filled(seed, samples) {
  const random = mulberry32(seed)

  return { samples: fillNoise(new Float32Array(samples), random), next: random() }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/noise-plan.js',
  tracked: true,
  build() {
    const layerDraws = drawLists(SEED_LAYERS, 6, 2).map((draws) => draws.slice(0, 2))
    const burstDraws = drawLists(SEED_BURSTS, 12, 3)

    return {
      constants: encodeValue({
        NOISE_SECONDS, SAMPLE_SPAN, LAYER_Q, LAYER_RATE, LAYER_RATE_RANGE, LAYER_EASE_SECONDS,
        BURST_Q, BURST_TUNE, BURST_TUNE_RANGE, BURST_END_LEVEL, BURST_START_RANGE,
        BURST_TAIL_SECONDS,
      }),
      groups: {
        noiseLength: table(noiseLength, SAMPLE_RATES.map((rate) => [rate])),
        fillNoise: covering('fillNoise', table(filled, BUFFERS), {
          'a sample is below zero': [4, (answer) =>
            answer.samples.some((/** @type {number} */ sample) => sample < 0)],
          'a sample is above zero': [4, (answer) =>
            answer.samples.some((/** @type {number} */ sample) => sample > 0)],
          'nothing is filled': [1, (answer) => answer.samples.length === 0],
        }),
        layerPlan: table(
          (type, frequency, q, draws) => {
            const source = scriptedDraws(draws)

            return { plan: layerPlan(type, frequency, q, source.random), taken: source.taken() }
          },
          [
            ...cross(FILTERS, FREQUENCIES, QS, [layerDraws[0], [EDGE_DRAWS[0]], [EDGE_DRAWS[1]]]),
            ...layerDraws.map((draws, index) =>
              [FILTERS[index % FILTERS.length], FREQUENCIES[index % 3], QS[index % 4], draws]),
          ],
        ),
        burstPlan: covering('burstPlan', table(
          (type, frequency, q, level, seconds, draws) => {
            const source = scriptedDraws(draws)
            const shape = q === undefined
              ? { type, frequency, level, seconds }
              : { type, frequency, q, level, seconds }

            return { plan: burstPlan(shape, source.random), taken: source.taken() }
          },
          [
            ...cross(FILTERS, FREQUENCIES, QS, [LEVELS[0]], [LENGTHS[0]], burstDraws.slice(0, 2)),
            ...cross([FILTERS[2]], [900], [0.6], LEVELS, LENGTHS, burstDraws.slice(2, 4)),
            ...burstDraws.map((draws, index) => [
              FILTERS[index % FILTERS.length], [900, 600, 1800, 2400, 1500, 420, 700][index % 7],
              QS[index % 4], LEVELS[index % 2], LENGTHS[index % 3], draws,
            ]),
          ],
        ), {
          'the shape names no sharpness': [20, (_, [, , q]) => q === 'undefined'],
          'the burst starts at the head of the loop': [5, (answer) => answer.plan.offset === 0],
        }),
      },
    }
  },
}
