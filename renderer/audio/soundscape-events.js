// @ts-check

import { frameLength } from '../frame-step.js'
import { burstPlan } from './noise-plan.js'
import { birdCallPlan, cricketChirpPlan, frogCroakPlan } from './wildlife-calls.js'

// The plain rule of the soundscape's short sounds: when a footstep falls, when a bird, a
// cricket or a frog calls and when the fire crackles, each worked out in full.
// `soundscape.js` plays them. No audio device, so this file loads under Node and the
// rule can be tested there. `native/rules/src/audio/soundscape_events/` is the same rule
// in Rust.

/**
 * How each surface sounds underfoot: the filter a step's burst of noise goes through
 * (`frequency` in hertz, `q` its sharpness), how loud it starts and how many seconds it
 * takes to die away.
 *
 * Every level in this file was set by measuring the mix, not by ear: a calm meadow reads
 * about a third as loud as steady rain, and a storm about half as loud again as rain.
 */
export const STEPS = Object.freeze({
  grass: Object.freeze({ type: 'bandpass', frequency: 900, q: 0.6, level: 0.18, seconds: 0.12 }),
  dirt: Object.freeze({ type: 'bandpass', frequency: 600, q: 0.7, level: 0.23, seconds: 0.1 }),
  sand: Object.freeze({ type: 'highpass', frequency: 1800, q: 0.4, level: 0.13, seconds: 0.14 }),
  snow: Object.freeze({ type: 'bandpass', frequency: 2400, q: 1.6, level: 0.18, seconds: 0.16 }),
  stone: Object.freeze({ type: 'bandpass', frequency: 1500, q: 2.2, level: 0.29, seconds: 0.07 }),
  wood: Object.freeze({ type: 'bandpass', frequency: 420, q: 3, level: 0.36, seconds: 0.09 }),
  water: Object.freeze({ type: 'lowpass', frequency: 700, q: 0.5, level: 0.25, seconds: 0.3 }),
})

/** Slower than this, in meters per second, the avatar makes no footsteps. */
export const STEPS_FROM_SPEED = 0.3

/** A walker takes one stride for every this many meters per second of speed, each second. */
export const METERS_PER_STRIDE = 1.5

/** The most strides a second, however fast the avatar goes. */
export const FASTEST_STRIDES = 3.2

/** Feet that fall in one stride. */
export const STEPS_PER_STRIDE = 2

/** How long after the sound starts the first call may come, in seconds. */
export const FIRST_CALL_SECONDS = 2

/** How long until the next look for a caller where nothing can call, in seconds. */
export const NO_CALL_SECONDS = 1

/** Places with no more life than this, 0–1, have no calls at all. */
export const CALLS_FROM_LIFE = 0.05

/**
 * Birds sing when there is more daylight than `BIRDS_FROM_DAY`, 0–1, and during the dawn
 * chorus from `BIRDS_EARLIER` less than that: they start before the sun is up.
 */
export const BIRDS_FROM_DAY = 0.5
export const BIRDS_EARLIER = 0.3

/** How loud a bird call is where the place is full of life. */
export const BIRD_LEVEL = 0.1

/** The hardest rain takes this share off the birds' loudness. */
export const BIRDS_HUSHED_BY_RAIN = 0.8

/** At the height of the dawn chorus the birds are this share louder. */
export const CHORUS_LOUDER = 0.4

/**
 * Where the place is full of life the next bird call comes after `BIRD_WAIT` seconds plus
 * up to `BIRD_WAIT_RANGE` more; less life makes the wait longer in proportion.
 */
export const BIRD_WAIT = 1
export const BIRD_WAIT_RANGE = 5

/** At the height of the dawn chorus calls come one plus this many times as often. */
export const CHORUS_OFTENER = 3

/** In marshy country this share of the night's calls are frogs and the rest crickets. */
export const FROG_SHARE = 0.6

/** How loud a frog's croak and a cricket's chirp are where the place is full of life. */
export const FROG_LEVEL = 0.07
export const CRICKET_LEVEL = 0.04

/** The night's next call comes after `NIGHT_WAIT` seconds plus up to `NIGHT_WAIT_RANGE`. */
export const NIGHT_WAIT = 0.25
export const NIGHT_WAIT_RANGE = 0.9

/** How long after the sound starts the first crackle may come, in seconds. */
export const FIRST_CRACKLE_SECONDS = 0.3

/**
 * One crackle of a fire, before its loudness is drawn: a sharp tick high in the noise
 * (`frequency` in hertz, `q` its sharpness) that dies away in `seconds`.
 */
export const CRACKLE = Object.freeze({ type: 'bandpass', frequency: 2600, q: 3, seconds: 0.03 })

/** The loudest crackle of a fire right beside the listener. */
export const CRACKLE_LEVEL = 0.14

/** The next crackle comes after `CRACKLE_WAIT` seconds plus up to `CRACKLE_WAIT_RANGE`. */
export const CRACKLE_WAIT = 0.03
export const CRACKLE_WAIT_RANGE = 0.3

/**
 * @typedef {{ kind: 'step' | 'crackle', plan: import('./noise-plan.js').BurstPlan }
 *   | { kind: 'bird' | 'cricket' | 'frog', plan: import('./wildlife-calls.js').Call }} Sound
 *   One short sound to play now: a burst of noise or an animal's call.
 */

/**
 * @typedef {object} SoundTimers
 * @property {number} stride - How much of a step the walk has covered since the last
 *   foot fell, 0–1.
 * @property {number} nextCall - How long until the next call may come, in seconds.
 * @property {number} nextCrackle - How long until the next crackle may come, in seconds.
 */

/**
 * Creates the timing of the soundscape's short sounds.
 *
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, as
 *   `Math.random` is.
 * @returns {{ update: (dt: number, scene: import('./soundscape.js').Scene) => Sound[],
 *   timers: () => SoundTimers }} Call `update` each frame with the frame's length in
 *   seconds, as `frameLength` takes it, and what there is to hear. It gives the sounds
 *   that start in this frame, in the order they were worked out: at most one footstep,
 *   then one call, then one
 *   crackle. `timers` gives where the timing stands, which the tests and the fixture
 *   that the Rust port is held to read.
 */
export function createSoundEvents(random = Math.random) {
  let stride = 0
  let nextCall = FIRST_CALL_SECONDS
  let nextCrackle = FIRST_CRACKLE_SECONDS

  /** @type {(dt: number, scene: import('./soundscape.js').Scene) => Sound[]} */
  const update = (dt, scene) => {
    /** @type {Sound[]} */
    const sounds = []
    const dry = scene.underwater ? 0 : 1
    const step = frameLength(dt)

    if (scene.onFoot && scene.speed > STEPS_FROM_SPEED) {
      stride += Math.min(FASTEST_STRIDES, scene.speed / METERS_PER_STRIDE) * STEPS_PER_STRIDE * step

      if (stride >= 1) {
        // One foot falls in a frame. No frame is long enough for two (`FASTEST_STRIDES`
        // by `STEPS_PER_STRIDE` by the longest step is 0.64 of a step); were one ever to
        // be, the whole steps it skipped are dropped: kept, they would rattle out one a
        // frame afterwards.
        stride -= Math.floor(stride)
        sounds.push({ kind: 'step', plan: burstPlan(STEPS[scene.surface], random) })
      }
    }

    nextCall -= step

    if (nextCall <= 0 && dry && !scene.sheltered && scene.life > CALLS_FROM_LIFE) {
      // Birds sing through the day and loudest and oftenest at first light.
      const chorus = scene.chorus ?? 0

      if (scene.day > BIRDS_FROM_DAY - BIRDS_EARLIER * chorus) {
        const level = BIRD_LEVEL * scene.life * (1 - scene.rain * BIRDS_HUSHED_BY_RAIN)
          * (1 + CHORUS_LOUDER * chorus)

        sounds.push({ kind: 'bird', plan: birdCallPlan(level, random) })
        nextCall = (BIRD_WAIT + random() * BIRD_WAIT_RANGE) / scene.life
          / (1 + CHORUS_OFTENER * chorus)
      }
      else {
        // In the marsh the frogs take over most of the night from the crickets.
        if (scene.frogs && random() < FROG_SHARE) {
          sounds.push({ kind: 'frog', plan: frogCroakPlan(FROG_LEVEL * scene.life, random) })
        }
        else {
          sounds.push(
            { kind: 'cricket', plan: cricketChirpPlan(CRICKET_LEVEL * scene.life, random) })
        }

        nextCall = NIGHT_WAIT + random() * NIGHT_WAIT_RANGE
      }
    }
    else if (nextCall <= 0) {
      nextCall = NO_CALL_SECONDS
    }

    nextCrackle -= step

    if (nextCrackle <= 0 && scene.fire > 0) {
      const level = CRACKLE_LEVEL * scene.fire * random()

      sounds.push({ kind: 'crackle', plan: burstPlan({ ...CRACKLE, level }, random) })
      nextCrackle = CRACKLE_WAIT + random() * CRACKLE_WAIT_RANGE
    }

    return sounds
  }

  return { update, timers: () => ({ stride, nextCall, nextCrackle }) }
}
