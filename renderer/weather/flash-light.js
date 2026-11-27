// @ts-check

// The plain rule of how much a flash of lightning lights the world. It imports only the
// lights' strengths, so it loads under Node. `native/rules/src/atmosphere/flash_lift.rs` is
// the same rule in Rust.

import { SKY_GAIN, SUN_INTENSITY } from '../lighting.js'

/**
 * A flash at its brightest takes the light, and the haze, this share of the way from what
 * is already there to a clear noon's. A flash is bright against the light it falls on: at
 * night it lifts the land to half a noon's light, under a storm's dark day it more than
 * doubles the light, and as the light already there nears a clear noon's it adds less and
 * less. It never reaches a clear noon, so a picture that holds a clear noon's light without
 * clipping holds a flash's too.
 */
export const FLASH_LIFT = 0.5

/**
 * A clear noon's light on a surface that faces up, counted in shares of a clear noon's sky
 * light: the sun at its full share (1), counted as sky light by the two lights' strengths,
 * and the sky at its full share (1; `ambient` in daylight.js is a share of midday).
 */
export const CLEAR_NOON_LIGHT = SUN_INTENSITY / SKY_GAIN + 1

/**
 * The sky light a flash adds, as a share of a clear noon's sky light: `FLASH_LIFT` of what
 * the light already there lacks of a clear noon's, times how bright the flash is.
 *
 * @param {number} flash - How bright lightning is right now, 0–1.
 * @param {number} sunLevel - Sunlight or moonlight right now, as a share of clear noon.
 * @param {number} skyLevel - Sky light right now before the flash, as a share of clear noon.
 * @returns {number} Sky light to add, as a share of clear noon, 0 or more.
 */
export function flashSky(flash, sunLevel, skyLevel) {
  const already = sunLevel * (SUN_INTENSITY / SKY_GAIN) + skyLevel

  return flash * FLASH_LIFT * Math.max(0, CLEAR_NOON_LIGHT - already)
}
