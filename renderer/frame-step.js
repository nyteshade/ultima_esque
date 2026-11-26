// @ts-check

// The plain rule of how long a frame is taken to have lasted. Everything that moves by
// the frame's time takes its length from here, whether it is told the length (the
// weather, the leaves, the herds) or the time now and the time before (a chunk's sails
// and people at their work), so a length that is not a finite number, one that runs
// backwards and one that is very long are each decided once. No imports, so this file
// loads under Node. `native/rules/src/frame_step.rs` is the same rule in Rust.

/**
 * The longest a frame is taken to have lasted, in seconds. A chunk that was out of sight
 * was not told the time, and must not leap ahead by all it missed when it is seen again;
 * and a page left in the background must not come back a minute older in one step.
 * Ten frames a second is the slowest the game is taken to run at: below that it slows
 * down instead of taking longer steps.
 */
export const LONGEST_STEP = 0.1

/**
 * Says how long a frame is taken to have lasted, from the length it was measured at.
 * Every rule that is told a frame's length passes it through here first.
 *
 * @param {number} length - The frame's measured length, in seconds.
 * @returns {number} The length to use, in seconds: 0 for a length that is not a finite
 *   number (a clock that gave no answer must not stick in what is added up from it) and
 *   for one below 0 (a clock that ran backwards), and never more than `LONGEST_STEP`.
 */
export function frameLength(length) {
  if (!Number.isFinite(length) || length <= 0) {
    return 0
  }

  return Math.min(LONGEST_STEP, length)
}

/**
 * Says how long the frame lasted, from the time now and the time of the frame before.
 *
 * @param {number} seconds - The frame's time, in seconds.
 * @param {number} last - The time of the frame before, in seconds.
 * @returns {number} The step, in seconds, as `frameLength` takes the difference.
 */
export function frameStep(seconds, last) {
  return frameLength(seconds - last)
}
