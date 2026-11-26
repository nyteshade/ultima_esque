// @ts-check

import { BIRD_SLIDE_SECONDS, BIRD_VOICE, CRICKET_VOICE, FROG_VOICE } from './wildlife-calls.js'

// The audio device's side of the wildlife's calls. What each call is (its tones, pitches
// and place between the ears) is worked out by `wildlife-calls.js`, which is the rule
// and is tested without a device.

/**
 * Plays one bird call: a few quick whistles that slide in pitch.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioNode} output - Where the call plays into.
 * @param {import('./wildlife-calls.js').Call} call - The call, from `birdCallPlan`.
 */
export function playBirdCall(context, output, call) {
  const pan = context.createStereoPanner()

  pan.pan.value = call.pan
  pan.connect(output)

  for (const whistle of call.tones) {
    const start = context.currentTime + whistle.start
    const tone = context.createOscillator()
    const gain = context.createGain()

    tone.type = /** @type {OscillatorType} */ (BIRD_VOICE.wave)
    tone.frequency.setValueAtTime(whistle.frequency, start)
    tone.frequency.exponentialRampToValueAtTime(
      /** @type {number} */ (whistle.slideTo), start + BIRD_SLIDE_SECONDS)
    gain.gain.setValueAtTime(0, start)
    gain.gain.linearRampToValueAtTime(call.level, start + BIRD_VOICE.attack)
    gain.gain.exponentialRampToValueAtTime(BIRD_VOICE.fadeTo, start + BIRD_VOICE.fade)
    tone.connect(gain).connect(pan)
    tone.start(start)
    tone.stop(start + BIRD_VOICE.stop)
  }
}

/**
 * Plays one cricket chirp: a burst of very fast, high pulses.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioNode} output - Where the chirp plays into.
 * @param {import('./wildlife-calls.js').Call} call - The chirp, from `cricketChirpPlan`.
 */
export function playCricketChirp(context, output, call) {
  const pan = context.createStereoPanner()

  pan.pan.value = call.pan
  pan.connect(output)

  for (const pulse of call.tones) {
    const start = context.currentTime + pulse.start
    const tone = context.createOscillator()
    const gain = context.createGain()

    tone.type = /** @type {OscillatorType} */ (CRICKET_VOICE.wave)
    tone.frequency.value = pulse.frequency
    gain.gain.setValueAtTime(0, start)
    gain.gain.linearRampToValueAtTime(call.level, start + CRICKET_VOICE.attack)
    gain.gain.linearRampToValueAtTime(CRICKET_VOICE.fadeTo, start + CRICKET_VOICE.fade)
    tone.connect(gain).connect(pan)
    tone.start(start)
    tone.stop(start + CRICKET_VOICE.stop)
  }
}

/**
 * Plays one frog's croak: a low, rasping note made of slow pulses, rising a little.
 *
 * @param {AudioContext} context - The audio context.
 * @param {AudioNode} output - Where the croak plays into.
 * @param {import('./wildlife-calls.js').Call} call - The croak, from `frogCroakPlan`.
 */
export function playFrogCroak(context, output, call) {
  const pan = context.createStereoPanner()

  pan.pan.value = call.pan
  pan.connect(output)

  for (const pulse of call.tones) {
    const start = context.currentTime + pulse.start
    const tone = context.createOscillator()
    const gain = context.createGain()

    tone.type = /** @type {OscillatorType} */ (FROG_VOICE.wave)
    tone.frequency.setValueAtTime(pulse.frequency, start)
    gain.gain.setValueAtTime(0, start)
    gain.gain.linearRampToValueAtTime(call.level, start + FROG_VOICE.attack)
    gain.gain.linearRampToValueAtTime(FROG_VOICE.fadeTo, start + FROG_VOICE.fade)
    tone.connect(gain).connect(pan)
    tone.start(start)
    tone.stop(start + FROG_VOICE.stop)
  }
}
