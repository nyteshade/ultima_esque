// @ts-check

import {
  ANIMALS, createYardFlock, FEATHERS, HENS,
} from '../../../renderer/interiors/yard-flock.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { boxedYard } from '../plan-facts.mjs'

/** Frames in each scripted run, and how often the animals are recorded. */
const FRAMES = 1200
const RECORD_EVERY = 10

/**
 * Frame lengths a run mixes, in seconds: quick and slow frames, the longest step, a stall
 * past it (taken as the longest step), no time at all, and what no clock should give.
 */
const FRAME_LENGTHS = [
  1 / 120, 1 / 60, 1 / 60, 1 / 30, 1 / 30, 0.1, 0.3, 0, ...NO_LENGTHS,
]

/**
 * How much daylight a run has, 0–1: day, each side of where the hens go in (0.22),
 * night long enough for the sheep to lie right down, and day again.
 *
 * @param {number} frame - The frame's number.
 * @returns {number} The daylight.
 */
function daylight(frame) {
  const steps = [1, 0.5, 0.2200001, 0.22, 0.2199999, 0, 0, 0.3, 1, 1]

  return steps[Math.floor(frame / (FRAMES / steps.length))]
}

/**
 * Runs a village's animals through a script and records them every few frames.
 *
 * @param {number} seed - Seed of the script and of what the animals decide.
 * @param {number} halfW - Half the village's width, in meters.
 * @param {number} halfD - Half the village's depth, in meters.
 * @param {number[][]} boxes - What stands in it.
 * @returns {{ args: unknown[], result: unknown }} The script and, for each recorded
 *   frame, every animal as `[shown, walking, x, y, z, turn, rest, stride, down, nod, neck,
 *   legs]`.
 */
function run(seed, halfW, halfD, boxes) {
  const script = mulberry32(seed)
  const flock = createYardFlock(halfW, halfD, boxedYard(halfW, halfD, boxes), mulberry32(seed + 1))
  const steps = []
  const frames = []

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

    steps.push([dt, daylight(frame)])
    flock.update(dt, daylight(frame))

    if (frame % RECORD_EVERY === 0) {
      frames.push(flock.animals.map((animal) => [
        animal.shown, animal.walking, animal.x, animal.y, animal.z, animal.turn, animal.rest,
        animal.stride, animal.down, animal.nod, animal.neck, animal.legs,
      ]))
    }
  }

  return {
    args: /** @type {unknown[]} */ (
      encodeValue([halfW, halfD, boxes, seed + 1, steps, RECORD_EVERY])
    ),
    result: encodeValue({ hens: flock.animals.map((animal) => animal.hen), frames }),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/yard-flock.js',
  tracked: true,
  build() {
    const runs = [
      run(3421, 35, 30, [[0, -2, 1.2, 1.2], [-22, 12, 4.5, 3.5], [10, 18, 1.3, 1.5]]),
      // A yard so small that the animals are for ever turning back from its edge.
      run(3423, 7, 6.5, [[0, 0, 1, 1]]),
    ]
    const everyone = /** @type {any[]} */ (runs).flatMap((entry) => entry.result.frames.flat())
    const seen = {
      'a hen is shut in': everyone.filter((animal) => !animal[0]).length,
      'an animal walks': everyone.filter((animal) => animal[1]).length,
      'a sheep lies right down': everyone.filter((animal) => animal[8] === 1).length,
      'a sheep is getting up or down': everyone
        .filter((animal) => animal[8] > 0 && animal[8] < 1).length,
      'a hen pecks': everyone.filter((animal) => animal[9] > 0).length,
    }

    for (const [what, times] of Object.entries(seen)) {
      if (times < 20) {
        throw new Error(`yard animals: ${what} only ${times} times, and the fixture needs 20`)
      }
    }

    return { constants: { ANIMALS, HENS }, feathers: encodeValue(FEATHERS), groups: { runs } }
  },
}
