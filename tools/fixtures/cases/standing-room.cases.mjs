// @ts-check

import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { sweptPlaces } from '../plan-facts.mjs'
import { catching } from '../thrown.mjs'
import { AVATAR_RADIUS, standingRoom } from '../../../renderer/interiors/standing-room.js'

/** How many places along each side of a plan the avatar is tried at. */
const SAMPLES = 31

/** How far past the walls the places tried reach, in meters. */
const BEYOND = 1

/**
 * Tries the avatar at a grid of places over a plan and a little beyond its walls.
 *
 * @param {{ w: number, d: number }} plan - The plan.
 * @param {(x: number, z: number) => boolean} blocked - True where it can't stand.
 * @returns {string} One character per place, row by row from negative z: `#` where the
 *   avatar can't stand and `.` where it can. Place `i` of a row is at
 *   `(i / (SAMPLES - 1) * 2 - 1) * (plan.w / 2 + BEYOND)`, and rows likewise along z.
 */
function tried(plan, blocked) {
  let marks = ''

  for (let j = 0; j < SAMPLES; j++) {
    for (let i = 0; i < SAMPLES; i++) {
      const x = (i / (SAMPLES - 1) * 2 - 1) * (plan.w / 2 + BEYOND)
      const z = (j / (SAMPLES - 1) * 2 - 1) * (plan.d / 2 + BEYOND)

      marks += blocked(x, z) ? '#' : '.'
    }
  }

  return marks
}

/**
 * A crate's half size, and how far from where the avatar appears its middle must be to
 * leave that place clear: each a hair either side of touching.
 */
const HALF = 0.4
const TOUCHING = HALF + AVATAR_RADIUS
const OFFSETS = [0, TOUCHING - 1e-9, TOUCHING, TOUCHING + 1e-9, -TOUCHING + 1e-9, -TOUCHING, 3]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/standing-room.js',
  tracked: true,
  async build() {
    const fake = fakeDocument()
    const { PLANS } = await import('../../../renderer/interiors/plans.js')
    const { crate } = await import('../../../renderer/interiors/furniture.js')

    fake.remove()

    const plans = /** @type {Record<string, (seed: number, climate?: string) => any>} */ (PLANS)
    const stood = sweptPlaces().map(([kind, seed, climate]) => {
      const plan = plans[kind](seed, climate)
      const { blocked, spawn } = standingRoom(plan)

      return {
        args: /** @type {unknown[]} */ (encodeValue([kind, seed, climate])),
        result: encodeValue({ spawn, tried: tried(plan, blocked) }),
      }
    })
    // A made-up place with one crate in it, at or about where the avatar appears.
    const entered = catching((
      /** @type {string} */ title, /** @type {boolean} */ outdoor, /** @type {number} */ w,
      /** @type {number} */ d, /** @type {number} */ x, /** @type {number} */ z,
    ) => standingRoom({
      title, outdoor, w, d, h: 4, wall: '#888888', floor: '#777777', items: [crate(x, z, HALF * 2)],
    }).spawn)
    const refusals = [
      { title: 'store room', outdoor: false, w: 8, d: 10, z: 2.6 },
      { title: 'drill yard', outdoor: true, w: 60, d: 50, z: 20 },
    ].flatMap(({ title, outdoor, w, d, z }) => OFFSETS.flatMap((off) =>
      [[off, z], [0, z + off]].map(([cx, cz]) => {
        const args = [title, outdoor, w, d, cx, cz]

        return {
          args: /** @type {unknown[]} */ (encodeValue(args)),
          result: encodeValue(entered(...args)),
        }
      })))

    return {
      samples: SAMPLES,
      beyond: BEYOND,
      groups: {
        standingRoom: covering('standingRoom', stood, {
          'a place has room to stand and things in the way': [60, (result) =>
            result.tried.includes('#') && result.tried.includes('.')],
        }),
        refusals: covering('refusals', refusals, {
          'the avatar would appear inside something': [10, (result) =>
            result.throws === 'str:RangeError'],
          'the place is clear where the avatar appears': [10, (result) => 'x' in result],
        }),
      },
    }
  },
}
