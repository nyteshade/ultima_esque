// @ts-check

import { createIndoorStep, RUN_SPEED, WALK_SPEED } from '../../../renderer/interiors/indoor-step.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { between } from '../inputs.mjs'
import { boxedYard } from '../plan-facts.mjs'

/** Frames in each scripted run. */
const FRAMES = 700

/**
 * Frame lengths a run mixes, in seconds: quick and slow frames, the longest step, a stall
 * past it (taken as the longest step), no time at all, and what no clock should give.
 */
const FRAME_LENGTHS = [
  1 / 120, 1 / 60, 1 / 60, 1 / 30, 1 / 30, 0.1, 0.2, 0, ...NO_LENGTHS,
]

/** Ways the player pushes: every way, half way, not at all, and no number. */
const INTENTS = [
  [0, 1], [0, -1], [1, 0], [-1, 0], [1, 1], [-1, 1], [0.3, 0.4], [0, 0], [0, 0], [-0, 0], [NaN, 0],
]

/** Things standing in a made-up room 12 by 9 meters, as `[x, z, half width, half depth]`. */
const BOXES = [[0, 0, 1.2, 0.55], [-4, -2, 0.6, 1.05], [3.5, 2, 0.4, 0.4]]

/**
 * Walks the avatar through a script and records it after each frame.
 *
 * @param {number} seed - Seed of the script.
 * @returns {{ args: unknown[], result: unknown }} The script and, for each frame, the
 *   avatar as `[x, z, heading, speed]`.
 */
function run(seed) {
  const random = mulberry32(seed)
  const blocked = boxedYard(6, 4.5, BOXES)
  const step = createIndoorStep()
  const steps = []
  const walked = [[step.position.x, step.position.z, step.heading(), step.speed()]]
  let intent = INTENTS[0]
  let yaw = 0

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]
    // Now and then the avatar is put somewhere, as on going through a door.
    const moved = frame === 0 || random() < 0.01
      ? [between(random, -5, 5), between(random, 2.5, 4)]
      : null

    if (random() < 0.08) {
      intent = INTENTS[Math.floor(random() * INTENTS.length)]
      yaw = between(random, -4, 4)
    }

    if (moved) {
      step.moveTo(moved[0], moved[1])
    }

    const running = random() < 0.4

    steps.push([dt, intent[0], intent[1], running, yaw, moved])
    step.update(dt, { x: intent[0], y: intent[1] }, running, yaw, blocked)
    walked.push([step.position.x, step.position.z, step.heading(), step.speed()])
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([6, 4.5, BOXES, steps])),
    result: encodeValue(walked),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/indoor-step.js',
  tracked: true,
  build() {
    const runs = [run(3431), run(3432), run(3433)]
    const frames = /** @type {any[]} */ (runs).flatMap((entry) => {
      const walked = entry.result
      const steps = entry.args[3]

      return steps.map((/** @type {any} */ step, /** @type {number} */ index) =>
        ({ step, before: walked[index], after: walked[index + 1] }))
    })
    const pushing = frames.filter(({ step }) => Math.hypot(step[1], step[2]) > 0 && step[0] > 0)
    const seen = {
      'the avatar walks freely': pushing.filter(({ before, after, step }) =>
        !step[5] && before[0] !== after[0] && before[1] !== after[1]).length,
      'the avatar slides along something': pushing.filter(({ before, after, step }) =>
        !step[5] && (before[0] === after[0]) !== (before[1] === after[1])).length,
      'the avatar is stopped': pushing.filter(({ before, after, step }) =>
        !step[5] && before[0] === after[0] && before[1] === after[1]).length,
      'the avatar runs': pushing.filter(({ after }) => after[3] > WALK_SPEED + 1).length,
      'a frame of no length leaves the speed as it was': frames.filter(({ step, after }) =>
        step[0] === 0 && after[3] > 0).length,
    }

    for (const [what, times] of Object.entries(seen)) {
      if (times < 10) {
        throw new Error(`indoor walk: ${what} only ${times} times, and the fixture needs 10`)
      }
    }

    return { constants: { WALK_SPEED, RUN_SPEED }, groups: { runs } }
  },
}
