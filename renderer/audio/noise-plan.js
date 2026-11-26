// @ts-check

// The plain figures of the soundscape's noise: the samples of the loop every hiss, rush
// and rumble is made from, how a continuous layer of it is set up and how one short
// burst of it is shaped. `noise.js` hands these figures to the audio device. No imports
// and no audio device, so this file loads under Node and the rule can be tested there.
// `native/rules/src/audio/noise_plan/` is the same rule in Rust.

/** How long the loop of noise is, in seconds. */
export const NOISE_SECONDS = 4

/** A draw from 0 to 1 is stretched by this and dropped by one to span a sample, -1 to 1. */
export const SAMPLE_SPAN = 2

/** How sharp a layer's filter is where none is asked for (Web Audio's Q). */
export const LAYER_Q = 0.7

/**
 * A layer plays the loop at between `LAYER_RATE` and `LAYER_RATE + LAYER_RATE_RANGE`
 * times its recorded speed, so that no two layers repeat together.
 */
export const LAYER_RATE = 0.8
export const LAYER_RATE_RANGE = 0.4

/**
 * How fast a layer's loudness and filter frequency close on what they are set to: in
 * this many seconds they cover all but 1/e (37%) of the gap. It is the time constant
 * handed to Web Audio's `setTargetAtTime`; `easedToward` in `automation.js` is the curve.
 */
export const LAYER_EASE_SECONDS = 0.4

/** How sharp a burst's filter is where its shape names none (Web Audio's Q). */
export const BURST_Q = 0.8

/**
 * A burst's filter is tuned to between `BURST_TUNE` and `BURST_TUNE + BURST_TUNE_RANGE`
 * times its shape's frequency, so that no two footfalls sound the same.
 */
export const BURST_TUNE = 0.85
export const BURST_TUNE_RANGE = 0.3

/** The loudness a burst has died away to at its end, 0–1. Never 0: the fall is exponential. */
export const BURST_END_LEVEL = 0.0005

/** A burst starts up to this many seconds into the loop of noise. */
export const BURST_START_RANGE = 3

/** The noise of a burst plays on this long after its loudness has died away, in seconds. */
export const BURST_TAIL_SECONDS = 0.02

/**
 * @typedef {object} BurstShape
 * @property {BiquadFilterType} type - Filter shape.
 * @property {number} frequency - Filter frequency, in hertz, before it is tuned.
 * @property {number} [q] - Filter sharpness. `BURST_Q` where there is none.
 * @property {number} level - Loudness at the start, 0–1.
 * @property {number} seconds - How long the loudness takes to die away.
 */

/**
 * @typedef {object} BurstPlan
 * @property {BiquadFilterType} type - Filter shape.
 * @property {number} frequency - Filter frequency, in hertz.
 * @property {number} q - Filter sharpness.
 * @property {number} level - Loudness at the start, 0–1.
 * @property {number} seconds - How long the loudness takes to fall, exponentially, to
 *   `BURST_END_LEVEL`.
 * @property {number} offset - How far into the loop of noise the burst starts, in seconds.
 * @property {number} duration - How long the noise plays, in seconds.
 */

/**
 * @typedef {object} LayerPlan
 * @property {BiquadFilterType} type - Filter shape.
 * @property {number} frequency - Filter frequency, in hertz.
 * @property {number} q - Filter sharpness.
 * @property {number} rate - How fast the loop plays, as a multiple of its recorded speed.
 */

/**
 * How many samples the loop of noise holds.
 *
 * @param {number} sampleRate - Samples per second of the audio device.
 * @returns {number} The number of samples in `NOISE_SECONDS`.
 */
export function noiseLength(sampleRate) {
  return sampleRate * NOISE_SECONDS
}

/**
 * Fills a buffer with white noise: every sample its own draw, spread from -1 up to 1.
 *
 * @param {Float32Array} samples - The buffer to fill. It keeps each sample as the
 *   nearest single-precision float.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, as
 *   `Math.random` is. One draw is taken per sample, in order.
 * @returns {Float32Array} The same buffer.
 */
export function fillNoise(samples, random = Math.random) {
  for (let i = 0; i < samples.length; i++) {
    samples[i] = random() * SAMPLE_SPAN - 1
  }

  return samples
}

/**
 * Works out how one continuous layer of filtered noise is set up. It starts silent.
 *
 * @param {BiquadFilterType} type - Filter shape.
 * @param {number} frequency - Filter frequency, in hertz.
 * @param {number} [q] - Filter sharpness.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1. One draw
 *   is taken.
 * @returns {LayerPlan} The figures of the layer.
 */
export function layerPlan(type, frequency, q = LAYER_Q, random = Math.random) {
  return { type, frequency, q, rate: LAYER_RATE + random() * LAYER_RATE_RANGE }
}

/**
 * Works out one short burst of filtered noise: a footfall, a crackle, a splash.
 *
 * @param {BurstShape} shape - Its tone, loudness and length.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1. Two draws
 *   are taken: the tuning, then where in the loop the burst starts.
 * @returns {BurstPlan} The figures of the burst.
 */
export function burstPlan(shape, random = Math.random) {
  return {
    type: shape.type,
    frequency: shape.frequency * (BURST_TUNE + random() * BURST_TUNE_RANGE),
    q: shape.q ?? BURST_Q,
    level: shape.level,
    seconds: shape.seconds,
    offset: random() * BURST_START_RANGE,
    duration: shape.seconds + BURST_TAIL_SECONDS,
  }
}
