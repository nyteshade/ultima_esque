// @ts-check

import {
  BURST_END_LEVEL, burstPlan, fillNoise, LAYER_EASE_SECONDS, layerPlan, noiseLength,
} from './noise-plan.js'

// The audio device's side of the soundscape's noise. Every figure handed to it comes
// from `noise-plan.js`, which is the rule and is tested without a device.

/**
 * Makes a few seconds of white noise that loops without a click. Every hiss, rush and
 * rumble in the soundscape is this noise, filtered.
 *
 * @param {AudioContext} context - The audio context.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {AudioBuffer} The noise.
 */
export function createNoiseBuffer(context, random = Math.random) {
  const buffer = context.createBuffer(1, noiseLength(context.sampleRate), context.sampleRate)

  fillNoise(buffer.getChannelData(0), random)

  return buffer
}

/**
 * Starts a continuous layer of filtered noise, silent until its level is raised.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioBuffer} noise - Noise from `createNoiseBuffer`.
 * @param {AudioNode} output - Where the layer plays into.
 * @param {BiquadFilterType} type - Filter shape.
 * @param {number} frequency - Filter frequency, in hertz.
 * @param {number} [q] - Filter sharpness.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 * @returns {{ level: (value: number) => void, tune: (frequency: number) => void }}
 *   `level` eases the loudness toward a value and `tune` eases the filter frequency.
 */
export function noiseLayer(context, noise, output, type, frequency, q, random = Math.random) {
  const plan = layerPlan(type, frequency, q, random)
  const source = context.createBufferSource()
  const filter = context.createBiquadFilter()
  const gain = context.createGain()

  source.buffer = noise
  source.loop = true
  source.playbackRate.value = plan.rate
  filter.type = plan.type
  filter.frequency.value = plan.frequency
  filter.Q.value = plan.q
  gain.gain.value = 0
  source.connect(filter).connect(gain).connect(output)
  source.start()

  return {
    level: (value) => gain.gain.setTargetAtTime(value, context.currentTime, LAYER_EASE_SECONDS),
    tune: (value) =>
      filter.frequency.setTargetAtTime(value, context.currentTime, LAYER_EASE_SECONDS),
  }
}

/**
 * Plays one short burst of filtered noise from its worked-out figures.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioBuffer} noise - Noise from `createNoiseBuffer`.
 * @param {AudioNode} output - Where the burst plays into.
 * @param {import('./noise-plan.js').BurstPlan} plan - The burst, from `burstPlan`.
 */
export function playBurst(context, noise, output, plan) {
  const source = context.createBufferSource()
  const filter = context.createBiquadFilter()
  const gain = context.createGain()
  const now = context.currentTime

  source.buffer = noise
  filter.type = plan.type
  filter.frequency.value = plan.frequency
  filter.Q.value = plan.q
  gain.gain.setValueAtTime(plan.level, now)
  gain.gain.exponentialRampToValueAtTime(BURST_END_LEVEL, now + plan.seconds)
  source.connect(filter).connect(gain).connect(output)
  source.start(now, plan.offset, plan.duration)
}

/**
 * Plays one short burst of filtered noise: a footfall, a crackle, a splash.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioBuffer} noise - Noise from `createNoiseBuffer`.
 * @param {AudioNode} output - Where the burst plays into.
 * @param {import('./noise-plan.js').BurstShape} shape - Its tone, loudness and length.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1.
 */
export function noiseBurst(context, noise, output, shape, random = Math.random) {
  playBurst(context, noise, output, burstPlan(shape, random))
}
