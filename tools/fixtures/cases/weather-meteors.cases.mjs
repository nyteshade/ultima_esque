// @ts-check

import {
  createShootingStars, FIRST_STAR_WAIT, NIGHT_FROM, STAR_LIFE, STAR_REACH, STAR_RUN,
  STAR_WAIT, STAR_WAIT_RANGE, starPlace, starryNight, STREAK_LENGTH, STREAK_OPACITY,
  STREAK_WIDTH,
} from '../../../renderer/weather/shooting-star.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the drawn nights and of the scripted ones. */
const SEED_NIGHTS = 1491
const SEEDS = [1492, 1493, 1494, 1495, 1498, 1499]

/** A frame length, in seconds, many times over, for scripts that mix in a few odd ones. */
const ORDINARY = Array.from({ length: 40 }, () => 0.1)

/** A frame length under the longest step that adds up exactly, in seconds. */
const SIXTEENTH = 1 / 16

/** Shares from 0 to 1, their ends and what is not a number. */
const SHARES = [0, -0, 0.25, 0.5, 1, NaN]

/** How dark and clear the sky is in a script: at the edge, a hair either side, well clear. */
const NIGHTS = [0, NIGHT_FROM, NIGHT_FROM + 1e-12, 0.8, 1]

/**
 * Watches the sky through a scripted night.
 *
 * @param {number} seed - Seed of the script; the stars draw from the seed after it.
 * @param {number} frames - How many frames.
 * @param {number[]} frameLengths - The frame lengths the script mixes, in seconds.
 * @param {number[]} nights - How dark the script lets it be; one holds for a while.
 * @param {number[]} eye - Where the eye is, in meters: east, up, south.
 * @returns {{ args: unknown[], result: unknown }} The stars' seed, the script, each step
 *   `[dt, night]`, and the eye; and every frame in which a streak shows, as
 *   `[frame, start, path, done, opacity, place]`.
 */
function night(seed, frames, frameLengths, nights, eye) {
  const script = mulberry32(seed)
  const stars = createShootingStars(mulberry32(seed + 1000))
  const steps = []
  const seen = []
  let dark = nights[0]

  for (let frame = 0; frame < frames; frame++) {
    const dt = frameLengths[Math.floor(script() * frameLengths.length)]

    if (script() < 0.004) {
      dark = nights[Math.floor(script() * nights.length)]
    }

    const star = stars(dt, dark)

    steps.push([dt, dark])

    if (star.visible) {
      seen.push([frame, star.start, star.path, star.done, star.opacity, starPlace(star, eye)])
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([seed + 1000, steps, eye])),
    result: encodeValue(seen),
  }
}

/**
 * @param {number[][]} seen - The frames of a night in which a streak shows.
 * @returns {number} How many separate streaks those frames are of.
 */
const streaks = (seen) => new Set(seen.map((frame) => JSON.stringify(frame[1]))).size

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/weather/shooting-star.js',
  tracked: true,
  build() {
    return {
      constants: {
        FIRST_STAR_WAIT, NIGHT_FROM, STAR_LIFE, STAR_REACH, STAR_RUN, STAR_WAIT,
        STAR_WAIT_RANGE, STREAK_LENGTH, STREAK_OPACITY, STREAK_WIDTH,
      },
      groups: {
        starryNight: table(starryNight, [
          ...cross(SHARES, SHARES, [false, true]),
          ...seeded(SEED_NIGHTS, 100, (random) => [random(), random(), random() < 0.2]),
        ]),
        nights: covering('nights', [
          // A long dark night at a game's frame lengths.
          night(SEEDS[0], 6000, [1 / 30, 1 / 15, 0.1, 0], [1], [0, 0, 0]),
          // A night that clouds over and clears across the edge at which they are seen.
          night(SEEDS[1], 8000, [1 / 30, 1 / 15, 0.1], NIGHTS, [-2400.5, 80, 1e5]),
          // Long frames: each is taken as the longest step, so no streak is over within one.
          night(SEEDS[2], 6000, [0.25, 0.5, 0.75, 1, 80], [1, 1, 0.3], [1e5, 12, -0]),
          // Frame lengths no clock gives: backward and endless, among ordinary ones. Each
          // is a frame of no length.
          night(SEEDS[3], 3000, [...ORDINARY, -0.2, Infinity, -Infinity], [1], [3, 2, 1]),
          // One that is not a number: a frame of no length too, so the streaks go on.
          night(SEEDS[4], 3000, [...ORDINARY, ...ORDINARY, ...ORDINARY, NaN], [1], [3, 2, 1]),
          // Sixteenths of a second only, which add up exactly: the first wait runs out to
          // exactly nothing in a frame, and a streak is exactly its whole life old twelve
          // frames after it starts.
          night(SEEDS[5], 6000, [SIXTEENTH], [1], [0, 0, 0]),
        ], {
          'five streaks or more cross the sky': [6, (seen) => streaks(seen) >= 5],
          'a streak runs both ways round': [2, (seen) => {
            // Which side of its starting bearing a streak runs to is one draw in two.
            const sides = new Set(seen.map((/** @type {number[][]} */ [, start, path]) =>
              Math.sign(start[0] * path[2] - start[2] * path[0])))

            return sides.has(1) && sides.has(-1)
          }],
        }),
      },
    }
  },
}
