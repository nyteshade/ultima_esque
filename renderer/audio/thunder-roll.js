// @ts-check

// The plain rule of one roll of thunder: slowed noise through a filter that closes as
// the roll dies away. `soundscape.js` hands the figures to the audio device. No imports
// and no audio device, so this file loads under Node and the rule can be tested there.
// `native/rules/src/audio/thunder_roll.rs` is the same rule in Rust.

/** Thunder is the loop of noise played at this share of its recorded speed. */
export const THUNDER_RATE = 0.35

/** The filter thunder is heard through lets the low sounds pass. */
export const THUNDER_FILTER = 'lowpass'

/**
 * The filter opens at `THUNDER_FROM` hertz and closes, exponentially, to `THUNDER_TO`
 * hertz over `THUNDER_CLOSE_SECONDS`: a crack that sinks to a rumble.
 */
export const THUNDER_FROM = 900
export const THUNDER_TO = 90
export const THUNDER_CLOSE_SECONDS = 2.5

/** How long the roll takes to rise, in a straight line, from silence, in seconds. */
export const THUNDER_ATTACK_SECONDS = 0.05

/**
 * The roll has died away, exponentially, to `THUNDER_END_LEVEL` by `THUNDER_FADE_SECONDS`
 * after its start.
 */
export const THUNDER_END_LEVEL = 0.001
export const THUNDER_FADE_SECONDS = 3.5

/** The roll starts up to this many seconds into the loop of noise. */
export const THUNDER_START_RANGE = 2

/** How long the noise of the roll plays, in seconds. */
export const THUNDER_SECONDS = 3.6

/** How loud thunder is from a strike right overhead, 0–1. */
export const THUNDER_LEVEL = 0.5

/**
 * @typedef {object} ThunderPlan
 * @property {number} level - How loud the roll gets, 0–1.
 * @property {number} offset - How far into the loop of noise the roll starts, in seconds.
 */

/**
 * How loud a roll of thunder is by how long the sound takes to arrive, further off being
 * later and fainter, and by how much of the weather's sound reaches the listener.
 *
 * @param {number} delay - Seconds between the flash and the thunder.
 * @param {number} share - How much of the weather's sound reaches the listener, 0–1,
 *   from `weatherShare` in `soundscape-levels.js`: less under a roof, none under the sea.
 * @returns {number} Loudness, 0–1.
 */
export function thunderLevel(delay, share) {
  return THUNDER_LEVEL / (1 + delay) * share
}

/**
 * Works out one roll of thunder.
 *
 * @param {number} level - How loud the roll gets, 0–1.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, as
 *   `Math.random` is. One draw is taken.
 * @returns {ThunderPlan} What changes from roll to roll; the rest are the constants above.
 */
export function thunderPlan(level, random = Math.random) {
  return { level, offset: random() * THUNDER_START_RANGE }
}
