// @ts-check

// What the audio device does between the figures it is handed: how a level eases toward
// a new one, and the two shapes of ramp an envelope is drawn with. In the browser Web
// Audio runs these curves itself (`setTargetAtTime`, `linearRampToValueAtTime`,
// `exponentialRampToValueAtTime`), so nothing in `renderer/` calls this file, and
// `tests/audio-rules.test.mjs` fails if anything there comes to. It is kept for the
// native game's mixer, which has no Web Audio: every level the other rules here hand
// over (`LAYER_EASE_SECONDS` and `MUTE_EASE_SECONDS` to ease by, the attack and fade of a
// burst, a call and a roll of thunder to ramp by) names one of these three curves, and
// the mixer is to run them through `native/rules/src/audio/automation.rs`, the same rule
// in Rust, held to this file by the `audio-automation` fixture. This file is the Web
// Audio specification's formulas written out, and exists so that fixture has a
// JavaScript original to be made from.

/**
 * Where a value is, some time after it was set easing toward a target: Web Audio's
 * `setTargetAtTime`. The gap closes by 1/e (to 37%) every `timeConstant` seconds, and
 * easing in two steps comes to the same place as easing once over both.
 *
 * @param {number} from - The value when the easing began.
 * @param {number} target - The value being approached.
 * @param {number} seconds - How long ago the easing began, 0 or more.
 * @param {number} timeConstant - How long the gap takes to close to 37%, in seconds. At
 *   0 the value is the target at once.
 * @returns {number} The value now.
 */
export function easedToward(from, target, seconds, timeConstant) {
  if (timeConstant === 0) {
    return target
  }

  return target + (from - target) * Math.exp(-seconds / timeConstant)
}

/**
 * Where a value is part of the way along a straight ramp: Web Audio's
 * `linearRampToValueAtTime`.
 *
 * @param {number} from - The value where the ramp starts.
 * @param {number} to - The value where it ends.
 * @param {number} share - How much of the ramp's time has passed, 0–1.
 * @returns {number} The value there.
 */
export function linearRamp(from, to, share) {
  return from + (to - from) * share
}

/**
 * Where a value is part of the way along a ramp that changes by equal ratios in equal
 * times: Web Audio's `exponentialRampToValueAtTime`. Such a ramp cannot leave zero or
 * cross it: from zero, or between values of opposite sign, it stays where it started.
 *
 * @param {number} from - The value where the ramp starts.
 * @param {number} to - The value where it ends.
 * @param {number} share - How much of the ramp's time has passed, 0–1.
 * @returns {number} The value there.
 */
export function exponentialRamp(from, to, share) {
  if (from === 0 || from * to < 0) {
    return from
  }

  return from * Math.pow(to / from, share)
}
