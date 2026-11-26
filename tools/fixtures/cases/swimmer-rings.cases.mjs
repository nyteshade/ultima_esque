// @ts-check

import {
  createSwimmerRings, isWading, MOVING_FROM, SPLASH_SIZES, STROKE_SIZE, STROKES_MOVING,
  STROKES_TREADING, TREADING_SIZE, WADING_FROM,
} from '../../../renderer/swimmer-rings.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { cross } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds of the scripted swims. */
const SEEDS = [991, 992, 993]

/** Frames in each scripted swim, and the frame lengths it mixes, in seconds. */
const FRAMES = 900
const FRAME_LENGTHS = [1 / 120, 1 / 60, 0.1, 0]

/**
 * Heights of the ground under the avatar, in meters, with the sea at 0: dry land, the
 * beach, either side of where wading begins (0.15 deep), and the deep.
 */
const GROUNDS = [2, 0, -0.1, -0.15, -0.1500001, -0.4, -6]

/** Heights of what there is to stand on: the seabed, a floe's top, a bridge's deck. */
const FOOTINGS = [-6, -0.4, 0, 0.03, 0.5]

/**
 * A swim written out by hand, as `[dt, speed, flying, swimming, submerged, wading]` per
 * frame: it opens on frames of no length with the avatar already wading, so the first
 * ring is asked for with the count to the next stroke at exactly nothing. Treading
 * water it then counts down half a stroke a second, a ring every 2 s, which 32 frames
 * of a sixteenth of a second count out exactly (a frame is never taken to last longer
 * than a tenth), so every later ring falls on exactly nothing too. It ends on frames
 * whose length is not a length, which ask for nothing and leave the count as it was.
 */
const OPENING = [
  [0, 0, false, false, false, true], [0, 0, false, false, false, true],
  ...Array.from({ length: 70 }, () => [0.0625, 0, false, false, false, true]),
  ...[NaN, Infinity, -Infinity, -0.25].map((dt) => [dt, 0, false, false, false, true]),
  ...Array.from({ length: 30 }, () => [0.0625, 0, false, false, false, true]),
]

/** Both answers of a flag. */
const EITHER = [false, true]

/**
 * Runs the rule through a scripted swim and records the rings it asks for each frame.
 *
 * @param {number} seed - Seed of the script.
 * @returns {{ args: unknown[], result: unknown }} The script, as
 *   `[dt, speed, flying, swimming, submerged, wading]` per frame, and the sizes asked for.
 */
function swim(seed) {
  const random = mulberry32(seed)
  const rings = createSwimmerRings()
  const avatar = { speed: 0, flying: false, swimming: false, submerged: false }
  const steps = []
  const asked = []
  let wading = false

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

    // Now and then the avatar changes what it is doing.
    if (random() < 0.02) {
      avatar.speed = [0, 0.01, 0.0100001, 0.35, 0.9][Math.floor(random() * 5)]
    }

    if (random() < 0.01) {
      avatar.swimming = !avatar.swimming
    }

    if (random() < 0.01) {
      avatar.submerged = !avatar.submerged
    }

    if (random() < 0.005) {
      avatar.flying = !avatar.flying
    }

    if (random() < 0.02) {
      wading = !wading
    }

    steps.push([dt, avatar.speed, avatar.flying, avatar.swimming, avatar.submerged, wading])
    asked.push(rings(dt, avatar, wading))
  }

  return { args: /** @type {unknown[]} */ (encodeValue([steps])), result: encodeValue(asked) }
}

/**
 * Runs the rule through a swim written out frame by frame.
 *
 * @param {(number | boolean)[][]} steps - `[dt, speed, flying, swimming, submerged,
 *   wading]` per frame.
 * @returns {{ args: unknown[], result: unknown }} The script and the sizes asked for.
 */
function scripted(steps) {
  const rings = createSwimmerRings()
  const asked = steps.map(([dt, speed, flying, swimming, submerged, wading]) => rings(
    /** @type {number} */ (dt),
    /** @type {any} */ ({ speed, flying, swimming, submerged }),
    /** @type {boolean} */ (wading),
  ))

  return { args: /** @type {unknown[]} */ (encodeValue([steps])), result: encodeValue(asked) }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/swimmer-rings.js',
  tracked: true,
  build() {
    const opening = scripted(OPENING)
    const swims = [...SEEDS.map(swim), opening]

    // The count to the next stroke is exactly nothing on the first frame, and again
    // every 32nd frame after the two of no length, 1 less 32 times 0.0625 * 0.5, the
    // four frames of a broken clock not counted.
    const strokes = /** @type {number[][]} */ (opening.result)
      .flatMap((sizes, frame) => (sizes.length > 0 ? [frame] : []))

    if (strokes.join() !== '0,33,65,101') {
      throw new Error(`swimmer rings: the opening swim asks for rings on frames ${strokes}`)
    }
    const count = (/** @type {(sizes: number[]) => boolean} */ isOne) =>
      swims.reduce((sum, { result }) =>
        sum + /** @type {number[][]} */ (result).filter(isOne).length, 0)

    for (const [kind, fewest, found] of [
      ['a burst is sent', 20, count((sizes) => sizes.length >= 3)],
      ['a stroke leaves a ring', 60, count((sizes) => sizes.length === 1)],
      ['a burst and a stroke fall together', 1, count((sizes) => sizes.length === 4)],
    ]) {
      if (found < fewest) {
        throw new Error(`swimmer rings: ${found} frames where ${kind}, and it needs ${fewest}`)
      }
    }

    return {
      constants: encodeValue({
        SPLASH_SIZES, STROKE_SIZE, TREADING_SIZE, STROKES_MOVING, STROKES_TREADING, MOVING_FROM,
        WADING_FROM,
      }),
      groups: {
        isWading: table(
          (flying, submerged, ground, footing, sea) =>
            isWading({ speed: 0, flying, swimming: false, submerged }, ground, footing, sea),
          cross(EITHER, EITHER, GROUNDS, FOOTINGS, [0]),
        ),
        swims,
      },
    }
  },
}
