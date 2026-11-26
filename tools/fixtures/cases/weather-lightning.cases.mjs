// @ts-check

import {
  createLightning, FIRST_WAIT, FLASH_LIFE, FLICKER_MIDDLE, FLICKER_RATE, FLICKER_SWING,
  STRIKE_WAIT, STRIKES_ABOVE, THUNDER_DELAY,
} from '../../../renderer/weather/lightning.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'

/** Seeds of the scripted storms. */
const SEEDS = [1451, 1452, 1453, 1454, 1458, 1459]

/** A frame length, in seconds, many times over, for scripts that mix in a few odd ones. */
const ORDINARY = Array.from({ length: 40 }, () => 0.1)

/** A frame length under the longest step that adds up exactly, in seconds. */
const SIXTEENTH = 1 / 16

/** How strong the storm is in a script: at the edge, a hair either side, and well clear. */
const STORMS = [0, 0.5, STRIKES_ABOVE, STRIKES_ABOVE + 1e-12, 0.9, 1]

/**
 * Runs lightning through a scripted storm.
 *
 * @param {number} seed - Seed of the script; the lightning draws from the seed after it.
 * @param {number} frames - How many frames.
 * @param {number[]} frameLengths - The frame lengths the script mixes, in seconds.
 * @param {number[]} storms - The strengths of storm the script mixes; one holds for a while.
 * @returns {{ args: unknown[], result: unknown }} The lightning's seed and the script,
 *   each step `[dt, storm]`; and every frame in which there is a flash or a strike, as
 *   `[frame, flash, thunder]`, the last the delay before the thunder, in seconds, or
 *   missing when nothing struck in that frame.
 */
function storm(seed, frames, frameLengths, storms) {
  const script = mulberry32(seed)
  /** @type {number | undefined} */
  let thunder
  const lightning = createLightning((delay) => {
    thunder = delay
  }, mulberry32(seed + 1000))
  const steps = []
  const seen = []
  let strength = storms[0]

  for (let frame = 0; frame < frames; frame++) {
    const dt = frameLengths[Math.floor(script() * frameLengths.length)]

    if (script() < 0.01) {
      strength = storms[Math.floor(script() * storms.length)]
    }

    thunder = undefined

    const flash = lightning(dt, strength)

    steps.push([dt, strength])

    if (thunder !== undefined || flash !== 0) {
      seen.push([frame, flash, thunder])
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([seed + 1000, steps])),
    result: encodeValue(seen),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/lightning.js',
  tracked: true,
  build() {
    return {
      constants: {
        FIRST_WAIT, FLASH_LIFE, FLICKER_MIDDLE, FLICKER_RATE, FLICKER_SWING, STRIKE_WAIT,
        STRIKES_ABOVE, THUNDER_DELAY,
      },
      groups: {
        storms: covering('storms', [
          // A long storm at a game's frame lengths.
          storm(SEEDS[0], 12000, [1 / 120, 1 / 60, 1 / 30, 0], [1]),
          // A storm that comes and goes across the edge at which lightning strikes.
          storm(SEEDS[1], 12000, [1 / 60, 1 / 30], STORMS),
          // Long frames: each is taken as the longest step, so no flash is over within one
          // and no two waits run out in one.
          storm(SEEDS[2], 2400, [0.25, 0.5, 0.6, 3, 20], [1, 1, 0.5]),
          // Frame lengths no clock gives: backward and endless, among ordinary ones. Each
          // is a frame of no length.
          storm(SEEDS[3], 1500, [...ORDINARY, -0.5, Infinity, -Infinity], [1]),
          // One that is not a number: a frame of no length too, so the flash stays a
          // number and the strikes go on.
          storm(SEEDS[4], 1500, [...ORDINARY, ...ORDINARY, ...ORDINARY, NaN], [1]),
          // Sixteenths of a second only, which add up exactly: the first wait runs out to
          // exactly nothing in a frame, and a flash is exactly its whole life old eight
          // frames after a strike.
          storm(SEEDS[5], 4000, [SIXTEENTH], [1]),
        ], {
          'lightning strikes ten times or more': [6, (seen) =>
            seen.filter((/** @type {unknown[]} */ frame) => frame[2] !== 'undefined').length
              >= 10],
          'a flash flickers through a frame with no strike': [3, (seen) =>
            seen.some((/** @type {unknown[]} */ frame) => frame[2] === 'undefined')],
          'the flash is a number in every frame': [6, (seen) =>
            seen.every((/** @type {unknown[]} */ frame) => typeof frame[1] === 'number')],
        }),
      },
    }
  },
}
