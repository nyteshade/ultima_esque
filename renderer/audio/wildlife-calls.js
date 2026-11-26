// @ts-check

// The plain rule of the calls the wildlife makes: the notes of one bird call, one
// cricket chirp and one frog's croak, each as when it starts, at what pitch, and where
// between the ears. `wildlife.js` plays them. No imports and no audio device, so this
// file loads under Node and the rule can be tested there.
// `native/rules/src/audio/wildlife_calls/` is the same rule in Rust.

/**
 * @typedef {object} Voice
 * @property {OscillatorType} wave - The wave each tone is.
 * @property {number} attack - How long a tone takes to rise, in a straight line, from
 *   silence to the call's loudness, in seconds.
 * @property {number} fade - How long after its start a tone has died away to `fadeTo`,
 *   in seconds.
 * @property {number} fadeTo - The loudness a tone dies away to. Above 0 the fall is
 *   exponential; to 0 it is a straight line.
 * @property {number} stop - How long after its start a tone is cut off, in seconds.
 */

/**
 * @typedef {object} Tone
 * @property {number} start - When the tone starts, in seconds after the call does.
 * @property {number} frequency - Its pitch at the start, in hertz.
 * @property {number} [slideTo] - The pitch a bird's whistle has slid to, exponentially,
 *   `BIRD_SLIDE_SECONDS` later, in hertz. The other voices hold their pitch.
 */

/**
 * @typedef {object} Call
 * @property {number} pan - Where the call is between the ears: -1 left, 1 right.
 * @property {number} level - How loud each tone gets, 0–1.
 * @property {Tone[]} tones - Its tones, in the order they start.
 */

/** A bird whistles: pure tones, quick to rise and gone in under a tenth of a second. */
export const BIRD_VOICE = Object.freeze(
  { wave: 'sine', attack: 0.012, fade: 0.08, fadeTo: 0.0005, stop: 0.1 })

/** How long a whistle takes to slide from its first pitch to its last, in seconds. */
export const BIRD_SLIDE_SECONDS = 0.07

/** A bird's own pitch is between this and this plus `BIRD_PITCH_RANGE`, in hertz. */
export const BIRD_PITCH = 2200
export const BIRD_PITCH_RANGE = 2400

/** A call has from this many whistles to this many plus `BIRD_NOTES_RANGE`, less one. */
export const BIRD_NOTES = 2
export const BIRD_NOTES_RANGE = 4

/** Whistles follow each other by this plus up to `BIRD_GAP_RANGE`, in seconds. */
export const BIRD_GAP = 0.09
export const BIRD_GAP_RANGE = 0.06

/** A whistle starts at this share of the bird's pitch, plus up to `BIRD_FROM_RANGE`. */
export const BIRD_FROM = 0.9
export const BIRD_FROM_RANGE = 0.3

/** A whistle ends at this share of the bird's pitch, plus up to `BIRD_TO_RANGE`. */
export const BIRD_TO = 0.7
export const BIRD_TO_RANGE = 0.8

/** A cricket's pulses are buzzy and very short. */
export const CRICKET_VOICE = Object.freeze(
  { wave: 'triangle', attack: 0.004, fade: 0.02, fadeTo: 0, stop: 0.025 })

/** A cricket's pitch is between this and this plus `CRICKET_PITCH_RANGE`, in hertz. */
export const CRICKET_PITCH = 4200
export const CRICKET_PITCH_RANGE = 900

/** Pulses in one chirp, and the time from one to the next, in seconds. */
export const CRICKET_PULSES = 7
export const CRICKET_GAP = 0.028

/** A frog rasps: slow, harsh pulses. */
export const FROG_VOICE = Object.freeze(
  { wave: 'sawtooth', attack: 0.008, fade: 0.036, fadeTo: 0, stop: 0.04 })

/** A frog's pitch is between this and this plus `FROG_PITCH_RANGE`, in hertz. */
export const FROG_PITCH = 170
export const FROG_PITCH_RANGE = 110

/** A croak has from this many pulses to this many plus `FROG_PULSES_RANGE`, less one. */
export const FROG_PULSES = 5
export const FROG_PULSES_RANGE = 4

/** The time from one pulse of a croak to the next, in seconds. */
export const FROG_GAP = 0.045

/** Each pulse of a croak is this share of the frog's pitch higher than the one before. */
export const FROG_RISE = 0.03

/** A draw from 0 to 1 is stretched by this and dropped by one to place a call, -1 to 1. */
export const PAN_SPAN = 2

/**
 * Works out one bird call: a few quick whistles that slide in pitch.
 *
 * @param {number} level - Loudness, 0–1.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, as
 *   `Math.random` is. Drawn in order: the bird's pitch, how many whistles, where between
 *   the ears, then for each whistle its gap, its first pitch and its last.
 * @returns {Call} The call.
 */
export function birdCallPlan(level, random = Math.random) {
  const base = BIRD_PITCH + random() * BIRD_PITCH_RANGE
  const notes = BIRD_NOTES + Math.floor(random() * BIRD_NOTES_RANGE)
  const pan = random() * PAN_SPAN - 1
  /** @type {Tone[]} */
  const tones = []

  for (let note = 0; note < notes; note++) {
    const start = note * (BIRD_GAP + random() * BIRD_GAP_RANGE)
    const frequency = base * (BIRD_FROM + random() * BIRD_FROM_RANGE)
    const slideTo = base * (BIRD_TO + random() * BIRD_TO_RANGE)

    tones.push({ start, frequency, slideTo })
  }

  return { pan, level, tones }
}

/**
 * Works out one cricket chirp: a burst of very fast, high pulses.
 *
 * @param {number} level - Loudness, 0–1.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1. Drawn in
 *   order: the pitch, then where between the ears.
 * @returns {Call} The chirp.
 */
export function cricketChirpPlan(level, random = Math.random) {
  const pitch = CRICKET_PITCH + random() * CRICKET_PITCH_RANGE
  const pan = random() * PAN_SPAN - 1
  /** @type {Tone[]} */
  const tones = []

  for (let pulse = 0; pulse < CRICKET_PULSES; pulse++) {
    tones.push({ start: pulse * CRICKET_GAP, frequency: pitch })
  }

  return { pan, level, tones }
}

/**
 * Works out one frog's croak: a low, rasping note made of slow pulses, rising a little.
 *
 * @param {number} level - Loudness, 0–1.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1. Drawn in
 *   order: the pitch, how many pulses, then where between the ears.
 * @returns {Call} The croak.
 */
export function frogCroakPlan(level, random = Math.random) {
  const pitch = FROG_PITCH + random() * FROG_PITCH_RANGE
  const pulses = FROG_PULSES + Math.floor(random() * FROG_PULSES_RANGE)
  const pan = random() * PAN_SPAN - 1
  /** @type {Tone[]} */
  const tones = []

  for (let pulse = 0; pulse < pulses; pulse++) {
    tones.push({ start: pulse * FROG_GAP, frequency: pitch * (1 + pulse * FROG_RISE) })
  }

  return { pan, level, tones }
}
