// @ts-check

import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { between, seeded } from '../inputs.mjs'
import { sweptPlaces } from '../plan-facts.mjs'
import { planLayout } from '../../../renderer/interiors/plan-layout.js'

/** Seed for the drawn cameras. */
const SEED_CAMERAS = 3311

/** How many places along each side of a plan are asked about. */
const SAMPLES = 25

/**
 * Asks about a grid of places over a plan.
 *
 * @template T
 * @param {{ w: number, d: number }} plan - The plan.
 * @param {(x: number, z: number) => T} ask - What to ask of each place.
 * @returns {T[]} The answers, row by row from negative z. Place `i` of a row is at
 *   `(i / (SAMPLES - 1) - 0.5) * plan.w`, and rows likewise along z.
 */
function over(plan, ask) {
  const answers = []

  for (let j = 0; j < SAMPLES; j++) {
    for (let i = 0; i < SAMPLES; i++) {
      answers.push(ask((i / (SAMPLES - 1) - 0.5) * plan.w, (j / (SAMPLES - 1) - 0.5) * plan.d))
    }
  }

  return answers
}

/** The places whose cameras are tried: every roofed room, and one open-air place. */
const CAMERA_PLACES = [
  ['cottage', 3], ['cottage', 4], ['inn', 1], ['hall', 1], ['sanctum', 1], ['barracks', 2],
  ['great-hall', 1], ['throne-hall', 1], ['keep', 1],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/plan-layout.js',
  tracked: true,
  async build() {
    const fake = fakeDocument()
    const { PLANS } = await import('../../../renderer/interiors/plans.js')

    fake.remove()

    const plans = /** @type {Record<string, (seed: number, climate?: string) => any>} */ (PLANS)
    const layouts = sweptPlaces().map(([kind, seed, climate]) => {
      const plan = plans[kind](seed, climate)
      const layout = planLayout(plan)

      return {
        args: /** @type {unknown[]} */ (encodeValue([kind, seed, climate])),
        result: encodeValue({
          doors: layout.doors,
          haunts: layout.haunts,
          folk: layout.folk,
          lamps: layout.lamps,
          chimneys: layout.chimneys,
          sleepers: layout.sleepers,
          maxDistance: layout.maxDistance,
          pitch: layout.pitch,
          covered: over(plan, (x, z) => (layout.covered(x, z) ? '#' : '.')).join(''),
          clearance: over(plan, layout.clearanceAt),
        }),
      }
    })
    const confined = CAMERA_PLACES.flatMap(([kind, seed]) => {
      const plan = plans[/** @type {string} */ (kind)](/** @type {number} */ (seed))
      const layout = planLayout(plan)

      return [
        // Straight up, straight along one wall, and not moved at all.
        [{ x: 1, y: 30, z: 1 }, { x: 1, y: 1.5, z: 1 }],
        [{ x: 40, y: 1.5, z: 0 }, { x: 0, y: 1.5, z: 0 }],
        [{ x: 0, y: 1.5, z: -40 }, { x: 0, y: 1.5, z: 2 }],
        [{ x: 2, y: 1.5, z: 2 }, { x: 2, y: 1.5, z: 2 }],
        [{ x: 60, y: 60, z: 60 }, { x: 59, y: 59, z: 59 }],
        ...seeded(SEED_CAMERAS + /** @type {number} */ (seed), 40, (random) => {
          const focus = {
            x: between(random, -plan.w / 2, plan.w / 2),
            y: 1.5,
            z: between(random, -plan.d / 2, plan.d / 2),
          }

          return [{
            x: focus.x + between(random, -12, 12),
            y: focus.y + between(random, -1, 14),
            z: focus.z + between(random, -12, 12),
          }, focus]
        }),
      ].map(([position, focus]) => ({
        args: /** @type {unknown[]} */ (encodeValue([kind, seed, position, focus])),
        result: encodeValue(layout.confine(position, focus)),
      }))
    })

    return {
      samples: SAMPLES,
      groups: {
        planLayout: covering('planLayout', layouts, {
          'a place has townsfolk': [40, (result) => result.folk > 0],
          'a place has more lamps than cast light': [3, (result) => result.lamps.length === 6],
          'a place has someone with a bed': [10, (result) => result.sleepers],
          'a place has stalls to walk to': [10, (result) => result.haunts.length > 18],
          'a place has something the camera rises over': [40, (result) =>
            result.clearance.some((/** @type {number} */ height) => height > 0.4)],
        }),
        confine: covering('confine', confined, {
          'the camera is drawn in': [100, (kept, [, , position]) =>
            kept.x !== position.x || kept.y !== position.y || kept.z !== position.z],
          'the camera stays where it is': [40, (kept, [, , position]) =>
            kept.x === position.x && kept.y === position.y && kept.z === position.z],
        }),
      },
    }
  },
}
