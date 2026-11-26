// @ts-check

import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { fakeDocument } from '../fake-canvas.mjs'
import { planFacts, sweptPlaces } from '../plan-facts.mjs'

/**
 * Counts the items of one kind in a recorded plan.
 *
 * @param {any} facts - The plan's facts, encoded.
 * @param {string} kind - A builder's name.
 * @returns {number} How many of the plan's items that builder made.
 */
const count = (facts, kind) =>
  facts.items.filter((/** @type {any} */ item) => item.kind === `str:${kind}`).length

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/interiors/plans.js',
  tracked: true,
  async build() {
    const fake = fakeDocument()
    const { PLANS } = await import('../../../renderer/interiors/plans.js')

    fake.remove()

    const plans = /** @type {Record<string, (seed: number, climate?: string) => any>} */ (PLANS)
    const cases = sweptPlaces().map(([kind, seed, climate]) => {
      const { calls, facts } = planFacts(plans[kind](seed, climate))

      return {
        args: /** @type {unknown[]} */ (encodeValue([kind, seed, climate, calls])),
        result: encodeValue(facts),
      }
    })
    const of = (/** @type {string} */ kind) => (/** @type {any} */ _, /** @type {any[]} */ args) =>
      args[0] === `str:${kind}`

    // The sanctum's pillars stand in a ring, placed by a sine and a cosine; it is kept
    // apart so that every other plan can be held to the last bit.
    const ringed = (/** @type {any} */ entry) => entry.args[0] === 'str:sanctum'

    return {
      groups: {
        ring: cases.filter(ringed),
        plans: covering('plans', cases.filter((entry) => !ringed(entry)), {
          'a cottage is roomy': [2, (facts) => facts.title === 'str:cottage' && facts.w === 9.5],
          'a cottage is snug': [2, (facts) => facts.title === 'str:cottage' && facts.w === 8],
          'a cottage has a cat': [2, (facts) => count(facts, 'cat') === 1],
          'a cottage has nobody home': [1, (facts, args) =>
            of('cottage')(facts, args) && count(facts, 'person') === 0],
          'a cottage keeps crates': [2, (facts, args) =>
            of('cottage')(facts, args) && count(facts, 'crate') === 1],
          'a barracks has a second guard': [2, (facts, args) =>
            of('barracks')(facts, args) && count(facts, 'person') === 2],
          'a barracks has one guard': [2, (facts, args) =>
            of('barracks')(facts, args) && count(facts, 'person') === 1],
          'a town has a well in its square': [2, (facts, args) =>
            of('town')(facts, args) && count(facts, 'fountain') === 0],
          'a town has a fountain': [2, (facts, args) =>
            of('town')(facts, args) && count(facts, 'fountain') === 1],
          'a town has no trees': [3, (facts, args) =>
            of('town')(facts, args) && count(facts, 'tree') === 0],
          'a town has five stalls': [1, (facts) => count(facts, 'stall') === 5],
          'a town has two stalls': [1, (facts) => count(facts, 'stall') === 2],
          'a place is cold': [8, (facts) => facts.cold],
          'a place is bare': [8, (facts) => facts.bare],
          'a village has six cottages': [1, (facts, args) =>
            of('village')(facts, args) && count(facts, 'building') === 6],
          'a village has four cottages or fewer': [1, (facts, args) =>
            of('village')(facts, args) && count(facts, 'building') <= 4],
        }),
      },
    }
  },
}
