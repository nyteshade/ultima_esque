// @ts-check

// The plain rule of when lightning strikes and how its flash dies. It imports only another
// plain rule, so this file loads under Node. `native/rules/src/weather/lightning.rs` is the
// same rule in Rust.

import { frameLength } from '../frame-step.js'

/** A storm must be stronger than this, 0–1, for lightning to strike. */
export const STRIKES_ABOVE = 0.7

/** How long a storm must have raged before its first strike, in seconds. */
export const FIRST_WAIT = 6

/** The shortest and longest wait between one strike and the next, in seconds. */
export const STRIKE_WAIT = [3, 14]

/** How long a flash lasts, in seconds. */
export const FLASH_LIFE = 0.5

/**
 * A flash flickers as it dies: its brightness swings about `FLICKER_MIDDLE` of what is
 * left by `FLICKER_SWING` either way, `FLICKER_RATE` radians a second, which is between
 * four and five flickers in the half second.
 */
export const FLICKER_MIDDLE = 0.55
export const FLICKER_SWING = 0.45
export const FLICKER_RATE = 55

/**
 * The shortest and longest delay between a strike and its thunder, in seconds: sound
 * takes about three seconds a kilometer, so these are strikes from 140 m to 1.3 km off.
 */
export const THUNDER_DELAY = [0.4, 3.9]

/** How long ago the last strike is taken to have been before there has been one, in seconds. */
const LONG_AGO = 10

/**
 * Creates lightning for storms.
 *
 * Strikes come at uneven intervals while the storm is strong. Each one is a sharp flash
 * that flickers once or twice as it dies, and calls `onStrike` with how far off it was,
 * so thunder can follow after the right delay.
 *
 * @param {(seconds: number) => void} onStrike - Called at each strike with the delay
 *   before its thunder should be heard, in seconds.
 * @param {() => number} [random] - A source of numbers from 0 up to but not 1, which the
 *   strikes are drawn from. `Math.random` when left out.
 * @returns {(dt: number, storm: number) => number} Call each frame with the frame time,
 *   in seconds, which `frameLength` takes the length of, and how strong the storm is,
 *   0–1. Returns how bright the flash is right now, 0–1.
 */
export function createLightning(onStrike, random = () => Math.random()) {
  let wait = FIRST_WAIT
  let age = LONG_AGO

  return (dt, storm) => {
    const step = frameLength(dt)

    age += step

    if (storm > STRIKES_ABOVE) {
      wait -= step

      if (wait <= 0) {
        wait = STRIKE_WAIT[0] + random() * (STRIKE_WAIT[1] - STRIKE_WAIT[0])
        age = 0
        onStrike(THUNDER_DELAY[0] + random() * (THUNDER_DELAY[1] - THUNDER_DELAY[0]))
      }
    }

    if (age > FLASH_LIFE) {
      return 0
    }

    return Math.max(0, 1 - age / FLASH_LIFE)
      * (FLICKER_MIDDLE + FLICKER_SWING * Math.cos(age * FLICKER_RATE))
  }
}
