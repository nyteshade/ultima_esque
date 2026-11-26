// @ts-check

import { createTownsfolkWalks } from '../../../renderer/interiors/townsfolk-walks.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { between } from '../inputs.mjs'
import { boxedYard } from '../plan-facts.mjs'

/** Frames in each scripted run, and how often everyone is recorded. */
const FRAMES = 900
const RECORD_EVERY = 12

/**
 * Frame lengths a run mixes, in seconds: quick and slow frames, the longest step, a stall
 * past it (taken as the longest step), no time at all, and what no clock should give.
 */
const FRAME_LENGTHS = [
  1 / 120, 1 / 60, 1 / 60, 1 / 30, 1 / 30, 0.1, 0.25, 0, ...NO_LENGTHS,
]

/** Boxes standing in a made-up town, as `[x, z, half width, half depth]`, in meters. */
const BOXES = [[0, -30, 11, 6], [-30, 10, 6, 5], [28, 12, 7, 5], [8, 4, 1.5, 0.9], [0, 20, 3, 3]]

/** Doors and stalls its people walk to. */
const HAUNTS = [{ x: 0, z: -23 }, { x: -30, z: 16 }, { x: 28, z: 18 }, { x: 7.7, z: 6.75 }]

/**
 * How much daylight a run has, 0–1, frame by frame: day, dusk each side of where the
 * streets empty (0.35) and where lanterns are lit (0.4), night, and back.
 *
 * @param {number} frame - The frame's number.
 * @returns {number} The daylight.
 */
function daylight(frame) {
  const steps = [1, 0.4, 0.39999, 0.35001, 0.35, 0.2, 0, 0.36, 1]

  return steps[Math.floor(frame / (FRAMES / steps.length))]
}

/**
 * Runs the townsfolk through a script and records everyone every few frames.
 *
 * @param {number} seed - Seed of the script.
 * @param {number} count - How many townsfolk.
 * @param {number} halfW - Half the town's width, in meters.
 * @param {number} halfD - Half the town's depth, in meters.
 * @param {number[][]} boxes - What stands in it.
 * @param {{ x: number, z: number }[]} haunts - Where its people have reason to go.
 * @returns {{ args: unknown[], result: unknown }} The script, with who the townsfolk are
 *   and, for each recorded frame, everyone as
 *   `[out, lit, x, z, goal x, goal z, wait, stuck, turn, speed]` and where those abroad are.
 */
function run(seed, count, halfW, halfD, boxes, haunts) {
  const random = mulberry32(seed)
  const blocked = boxedYard(halfW, halfD, boxes)
  const folk = createTownsfolkWalks(count, halfW, halfD, blocked, haunts)
  const looks = folk.people.map((person) => ({ ...person.look, lantern: person.lantern }))
  const steps = []
  const frames = []
  // The visitor wanders, and now and then walks straight up to somebody.
  const visitor = { x: 0, z: halfD - 6 }

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]
    const someone = folk.people[Math.floor(random() * Math.max(1, count))]

    if (someone && random() < 0.02) {
      visitor.x = someone.at.x + between(random, -1.4, 1.4)
      visitor.z = someone.at.z + between(random, -1.4, 1.4)
    }
    else {
      visitor.x += between(random, -0.3, 0.3)
      visitor.z += between(random, -0.3, 0.3)
    }

    steps.push([dt, daylight(frame), visitor.x, visitor.z])
    folk.update(dt, daylight(frame), visitor)

    if (frame % RECORD_EVERY === 0) {
      frames.push({
        people: folk.people.map((person) => [
          person.out, person.lit, person.at.x, person.at.z, person.goal.x, person.goal.z,
          person.wait, person.stuck, person.turn, person.speed,
        ]),
        abroad: folk.abroad().map(({ x, z }) => [x, z]),
      })
    }
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue(
      [count, halfW, halfD, boxes, haunts.map(({ x, z }) => [x, z]), steps, RECORD_EVERY],
    )),
    result: encodeValue({ looks, frames }),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/townsfolk-walks.js',
  tracked: true,
  build() {
    const runs = [
      run(3401, 16, 58, 48, BOXES, HAUNTS),
      // Nowhere in particular to go.
      run(3402, 6, 35, 30, BOXES.slice(3), []),
      // So hemmed in that there is nowhere to go but the place by the gate, the last
      // resort.
      run(3403, 5, 12, 12, [[0, 0, 9, 9]], [{ x: 0, z: -2 }]),
      // A lane round a block: walks across it are gone round or given up.
      run(3405, 8, 16, 16, [[0, 0, 6, 6], [9, 0, 0.5, 4], [-9, 2, 0.5, 4]], [{ x: 0, z: 8 }]),
      // Nobody at all.
      run(3404, 0, 20, 20, [], HAUNTS),
    ]
    const everyone = /** @type {any[]} */ (runs).flatMap((entry) =>
      entry.result.frames.flatMap((/** @type {any} */ frame) => frame.people))
    const seen = {
      'someone is indoors': everyone.filter((person) => !person[0]).length,
      'a lantern is lit': everyone.filter((person) => person[1]).length,
      'someone is walking': everyone.filter((person) => person[9] > 0).length,
      'someone is going round something': everyone.filter((person) => person[7] > 0).length,
      'someone waits by the gate of last resort': everyone
        .filter((person) => person[4] === 0 && person[5] === 4).length,
    }

    for (const [what, times] of Object.entries(seen)) {
      if (times < 5) {
        throw new Error(`townsfolk: ${what} only ${times} times, and the fixture needs 5`)
      }
    }

    return { groups: { runs } }
  },
}
