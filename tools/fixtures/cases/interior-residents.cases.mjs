// @ts-check

import { BED_TOP, createResidentDays, NOT_THERE } from '../../../renderer/interiors/resident-days.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { between } from '../inputs.mjs'

/** Frames in each scripted run. */
const FRAMES = 420

/**
 * Frame lengths a run mixes, in seconds: quick and slow frames, the longest step, a stall
 * past it (taken as the longest step), no time at all, and what no clock should give.
 */
const FRAME_LENGTHS = [
  1 / 120, 1 / 60, 1 / 60, 1 / 30, 1 / 30, 0.1, 0.5, 0, ...NO_LENGTHS,
]

/**
 * The people of a made-up inn: one who stands all day, one with a bed, sitters who come
 * for part of the day (one through midnight), a guard with a bed, and one with no girth.
 */
const PEOPLE = [
  { x: -2.4, z: -4.3, turn: 0, trade: 'innkeeper', girth: 0.25 },
  { x: -0.4, z: -1.2, turn: 0.2, bed: { x: -3, z: -1.9 }, girth: 0.25 },
  { x: -4, z: 0.4, turn: 0, seat: 0.52, hours: [9, 1], girth: 0.25 },
  { x: 3.9, z: 3.1, turn: Math.PI, seat: 0.52, hours: [17.25, 0.5], girth: 0.25 },
  { x: 3.4, z: -2.2, turn: 2.72, seat: 0.52, hours: [6.5, 18.5], girth: 0.3 },
  { x: 1.9, z: 2.2, turn: Math.PI, trade: 'guard', bed: { x: -5.6, z: 0 }, hours: [5, 23], girth: 0 },
]

/**
 * Moments of a day a run steps through, as `[hour, daylight, fall]`: each side of
 * nightfall for sleepers (daylight 0.2), of the hours people keep, of the hour after
 * which rain brings sitters in (8), and of rain hard enough to (0.5).
 */
const MOMENTS = [
  [12, 1, 0], [18.49, 0.6, 0], [18.5, 0.6, 0], [19, 0.2000001, 0], [19.2, 0.2, 0],
  [19.4, 0.1999999, 0], [23, 0, 0], [0.49, 0, 0], [0.5, 0, 0], [1, 0, 0], [3, 0, 0.9],
  [5, 0.1, 0], [6.5, 0.4, 0], [7.9, 0.8, 0.9], [8, 0.8, 0.9], [8.01, 0.8, 0.5], [8.5, 0.8, 0.50001],
  [8.99, 1, 1], [9, 1, 0], [16, 1, 0.7], [17.25, 0.9, 0], [24, 0, 0], [0, 0, 0],
]

/**
 * Runs the residents through a script of a day and records everyone after each frame.
 *
 * @param {number} seed - Seed of the script.
 * @param {typeof PEOPLE} people - The people.
 * @returns {{ args: unknown[], result: unknown }} The script and, for each frame,
 *   everyone as `[away, asleep, lying, facing, half width]` and who is awake.
 */
function run(seed, people) {
  const random = mulberry32(seed)
  const days = createResidentDays(/** @type {any} */ (people))
  const steps = []
  const frames = []

  for (let frame = 0; frame < FRAMES; frame++) {
    const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]
    const [hour, day, fall] = MOMENTS[Math.floor(frame / (FRAMES / MOMENTS.length))]
    // The visitor is often right by somebody, on either side of how near they notice.
    const who = people[Math.floor(random() * Math.max(1, people.length))] ?? { x: 0, z: 0 }
    const reach = random() < 0.5 ? between(random, 0, 4.4) : between(random, 4.6, 9)
    const bearing = between(random, -Math.PI, Math.PI)
    const visitor = { x: who.x + Math.sin(bearing) * reach, z: who.z + Math.cos(bearing) * reach }

    steps.push([dt, hour, day, fall, visitor.x, visitor.z])
    days.update(dt, { light: { day, hour }, conditions: { fall } }, visitor)
    frames.push({
      residents: days.residents.map((resident) =>
        [resident.away, resident.asleep, resident.lying, resident.facing, resident.hw]),
      awake: days.awake(),
    })
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([people, steps])),
    result: encodeValue({
      beds: days.residents.map((resident) => resident.bedAt),
      seated: days.residents.map((resident) => resident.seated),
      frames,
    }),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/resident-days.js',
  tracked: true,
  build() {
    const runs = [run(3411, PEOPLE), run(3412, PEOPLE.slice(0, 2)), run(3413, [])]
    const everyone = /** @type {any[]} */ (runs).flatMap((entry) =>
      entry.result.frames.flatMap((/** @type {any} */ frame) => frame.residents))
    const seen = {
      'someone is away': everyone.filter((resident) => resident[0]).length,
      'someone is asleep': everyone.filter((resident) => resident[2]).length,
      'someone is out of the way': everyone.filter((resident) => resident[4] === NOT_THERE).length,
      'someone has turned from how they stand': everyone
        .filter((resident) => !resident[0] && !resident[2] && resident[3] !== 0).length,
    }

    for (const [what, times] of Object.entries(seen)) {
      if (times < 30) {
        throw new Error(`residents: ${what} only ${times} times, and the fixture needs 30`)
      }
    }

    return { constants: { BED_TOP, NOT_THERE }, groups: { runs } }
  },
}
