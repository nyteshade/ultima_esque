// @ts-check

// The plain rule of wet ground: how wet the ground is as rain comes on and stops, and what
// soaking does to its colour and its sheen. `ground-material.js` draws by it and
// `chunks.js` keeps it up to date. It imports only another plain rule, so this file loads
// under Node. `native/rules/src/wet_ground.rs` is the same rule in Rust.

import { frameLength } from '../frame-step.js'

/** How much of its colour soaked ground loses: wet earth and stone are darker. */
export const WET_DARKER = 0.28

/** How much smoother to light soaking rain makes the ground, as the roughness it takes off. */
export const WET_SMOOTHER = 0.55

/**
 * How long the ground takes to soak through as rain comes on, in seconds: what is left of
 * the gap between how wet it is and how wet the rain would leave it falls by e (to 37 in
 * 100) in this long. It is the pace the ground took when it closed 1 in 100 of the gap each
 * frame, at the 60 frames a second the browser version was tuned at:
 * 1 / (60 × −ln 0.99) = 1.658 s, which by the world's clock (an hour a minute) is under two
 * minutes of steady rain: about how long rain takes to darken dry earth and stone.
 */
export const SOAK_SECONDS = 1.658

/**
 * How long an hour of the world's clock lasts, in real seconds: one game hour passes each
 * minute. Same value as `DAY_SECONDS / 24` in daylight.js, which cannot be imported here
 * because it loads only in the browser; `native/rules/src/day_clock.rs` derives it.
 */
export const WORLD_HOUR_SECONDS = 60

/**
 * How many hours of the world's clock wet ground takes to dry by e (to 37 in 100 of its
 * wetness) once the rain has stopped or eased: wet paving and topsoil lose most of their
 * surface water in a few hours of mild weather, so after three hours (three minutes of play)
 * one twentieth of the wetness is left.
 */
export const DRYING_HOURS = 1

/** How long the ground takes to dry by e once the rain eases, in seconds. */
export const DRY_SECONDS = DRYING_HOURS * WORLD_HOUR_SECONDS

/**
 * How wet the ground is after a frame, 0 dry to 1 soaked. It eases toward how hard the
 * rain falls, soaking in `SOAK_SECONDS` while the rain is heavier than the ground is wet
 * and drying in `DRY_SECONDS` otherwise, as much in one long frame as in the many short
 * ones of the same time.
 *
 * @param {number} wetness - How wet it was, 0–1; 0 to begin with.
 * @param {number} rain - How hard rain is falling on it, 0–1: none where what falls is
 *   snow.
 * @param {number} dt - The frame's length, in seconds, as `frameLength` takes it.
 * @returns {number} 0–1.
 */
export function wetnessAfter(wetness, rain, dt) {
  const seconds = rain > wetness ? SOAK_SECONDS : DRY_SECONDS

  return wetness + (rain - wetness) * (1 - Math.exp(-frameLength(dt) / seconds))
}
