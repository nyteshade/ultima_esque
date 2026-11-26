// @ts-check

import {
  actionFor, BINDINGS, createDoubleTap, createSpeech, DOUBLE_TAP_MS, hailNumber, SKIP_HOURS,
  SPEECH_SECONDS, spokenTo, workingDaylight,
} from '../../../renderer/key-bindings.js'
import { covering } from '../coverage.mjs'
import { EDGE_NUMBERS } from '../edge-numbers.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seed for the drawn places. */
const SEED_PLACES = 3211

/**
 * Key codes: every one that is bound, some that are not, and the names every JavaScript
 * object carries, which the table of bindings does not list.
 */
const CODES = [
  ...Object.keys(BINDINGS), 'KeyW', 'KeyA', 'Digit4', 'Digit0', 'ShiftLeft', 'Enter', 'Escape',
  '', 'keye', 'E', 'constructor', '__proto__', 'toString', 'hasOwnProperty',
]

/**
 * Times of taps, in milliseconds: a first tap, one just inside the gap that counts as a
 * double tap, one exactly at it, one past it, three in a row, and a clock that runs back.
 */
const TAPS = [
  [1000], [1000, 1349.999], [1000, 1350], [1000, 1351], [0, 100, 200, 900, 1249, 1600],
  [5000, 4000, 4100], [0, 0], [NaN, 10, 20], [10, NaN, 20], [],
]

/** What is said and how time passes: `['say', words]` or `['tick', seconds]`. */
const TALK = [
  [['tick', 1], ['say', 'Fair day to you, traveller.'], ['tick', 0], ['tick', 2.5], ['tick', 2.5],
    ['tick', 1]],
  [['say', 'Move along, traveller.'], ['tick', 4.999], ['say', ''], ['tick', 0.002],
    ['say', 'Keep to the road after dark.'], ['tick', 4], ['say', 'Mind the bridges after rain.'],
    ['tick', 4], ['tick', 1.5]],
  [['say', 'one'], ['tick', -3], ['tick', 7.9], ['tick', 0.2], ['tick', NaN], ['say', 'two'],
    ['tick', 1]],
  // A frame is never taken to last longer than a tenth of a second, so a line's five
  // seconds pass in frames: it is still up after 49 of them and gone two later.
  [['say', 'Storm coming.'], ...Array.from({ length: 49 }, () => ['tick', 0.1]), ['tick', Infinity],
    ['tick', -Infinity], ['tick', 0.1], ['tick', 0.1], ['tick', 3600]],
]

/** How much of something there is, 0–1, each side of the fall that drives people in. */
const SHARES = [0, 0.3, 0.49999999999999994, 0.5, 0.5000000000000001, 1, NaN]

/** Who might be met: nobody, a traveller, and people with a post. */
const TRAVELLERS = [undefined, { x: 12.5, y: 200.25 }, { x: -3, y: 0.5 }]
const BYSTANDERS = [undefined, { x: 41.25, y: 97.5, trade: 'miller' }, { x: 7, y: 9, trade: 'angler' }]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/key-bindings.js',
  tracked: true,
  build() {
    const taps = (/** @type {number[]} */ times) => {
      const tap = createDoubleTap()

      return times.map((now) => tap(now))
    }
    const talk = (/** @type {[string, any][]} */ script) => {
      const speech = createSpeech()

      return script.map(([what, value]) => {
        speech[/** @type {'say' | 'tick'} */ (what)](/** @type {never} */ (value))

        return speech.speech()
      })
    }
    const hail = (/** @type {number} */ x, /** @type {number} */ y) => hailNumber({ x, y })
    const use = (
      /** @type {boolean} */ inside, /** @type {boolean} */ flying,
      /** @type {boolean} */ doorway, /** @type {any} */ traveller,
      /** @type {any} */ bystander,
    ) => {
      let asked = false
      const met = spokenTo({
        inside,
        flying,
        doorway,
        traveller,
        bystander: () => {
          asked = true

          return bystander
        },
      })

      return { met, asked }
    }

    return {
      constants: { DOUBLE_TAP_MS, SPEECH_SECONDS, SKIP_HOURS },
      bindings: encodeValue(BINDINGS),
      groups: {
        actionFor: covering('actionFor', table(actionFor, CODES.map((code) => [code])), {
          'the key is bound': [12, (action) => action !== 'undefined'],
          'the key does nothing': [12, (action) => action === 'undefined'],
        }),
        doubleTap: table(taps, TAPS.map((times) => [times])),
        speech: table(talk, TALK.map((script) => [script])),
        workingDaylight: table(workingDaylight, cross(SHARES, SHARES)),
        hailNumber: table(hail, [
          ...cross(EDGE_NUMBERS.slice(0, 12), [0, 7.25]),
          ...seeded(SEED_PLACES, 60, (random) =>
            [between(random, -9, 260), between(random, -9, 260)]),
        ]),
        spokenTo: covering('spokenTo', table(use, cross(
          [true, false], [true, false], [true, false], TRAVELLERS, BYSTANDERS,
        )), {
          'a traveller is spoken to': [4, (result) => result.met?.trade === 'str:traveller'],
          'someone at their work is spoken to': [2, (result) =>
            result.met && result.met.trade !== 'str:traveller'],
          'the door or the place comes first': [40, (result) => result.met === null],
          'nobody looks for someone at work': [40, (result) => !result.asked],
        }),
      },
    }
  },
}
