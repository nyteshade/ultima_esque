// @ts-check

import {
  BIRD_FROM, BIRD_FROM_RANGE, BIRD_GAP, BIRD_GAP_RANGE, BIRD_NOTES, BIRD_NOTES_RANGE,
  BIRD_PITCH, BIRD_PITCH_RANGE, BIRD_SLIDE_SECONDS, BIRD_TO, BIRD_TO_RANGE, BIRD_VOICE,
  birdCallPlan, CRICKET_GAP, CRICKET_PITCH, CRICKET_PITCH_RANGE, CRICKET_PULSES,
  CRICKET_VOICE, cricketChirpPlan, FROG_GAP, FROG_PITCH, FROG_PITCH_RANGE, FROG_PULSES,
  FROG_PULSES_RANGE, FROG_RISE, FROG_VOICE, frogCroakPlan, PAN_SPAN,
} from '../../../renderer/audio/wildlife-calls.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { drawLists, scriptedDraws } from '../scripted-draws.mjs'
import { table } from '../table.mjs'

/** Seeds for the draws of each animal's calls. */
const SEED_BIRDS = 1241
const SEED_CRICKETS = 1242
const SEED_FROGS = 1243

/** Seeded lists of draws per animal, and the most draws a call can take (five whistles). */
const LISTS = 60
const MOST_DRAWS = 3 + 3 * (BIRD_NOTES + BIRD_NOTES_RANGE - 1)

/** Loudnesses calls are asked for; the odd ones go to the first few lists only. */
const LEVELS = [0.1, 0.04, 0.07, 0.014, 0, 1, NaN, -0]

/**
 * @param {(level: number, random: () => number) => unknown} plan - One of the rules.
 * @returns {(level: number, draws: number[]) => unknown} The rule over written draws,
 *   answering the call and how many draws it took.
 */
const over = (plan) => (level, draws) => {
  const source = scriptedDraws(draws)

  return { call: plan(level, source.random), taken: source.taken() }
}

/**
 * @param {number} seed - Seed of the draws.
 * @returns {unknown[][]} `[level, draws]` for each case of one animal.
 */
const inputs = (seed) => drawLists(seed, LISTS, MOST_DRAWS).map((draws, index) =>
  [LEVELS[index % (index < 16 ? LEVELS.length : 4)], draws])

/**
 * @param {string} what - What the tones of this animal are called.
 * @param {number[]} counts - Every number of tones a call can have.
 * @returns {Record<string, [number, (answer: any) => boolean]>} That each count occurs.
 */
const everyCount = (what, counts) => Object.fromEntries(counts.map((count) =>
  [`a call has ${count} ${what}`, [8, (/** @type {any} */ answer) =>
    answer.call.tones.length === count]]))

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/audio/wildlife-calls.js',
  tracked: true,
  build() {
    return {
      constants: encodeValue({
        BIRD_VOICE, BIRD_SLIDE_SECONDS, BIRD_PITCH, BIRD_PITCH_RANGE, BIRD_NOTES,
        BIRD_NOTES_RANGE, BIRD_GAP, BIRD_GAP_RANGE, BIRD_FROM, BIRD_FROM_RANGE, BIRD_TO,
        BIRD_TO_RANGE, CRICKET_VOICE, CRICKET_PITCH, CRICKET_PITCH_RANGE, CRICKET_PULSES,
        CRICKET_GAP, FROG_VOICE, FROG_PITCH, FROG_PITCH_RANGE, FROG_PULSES, FROG_PULSES_RANGE,
        FROG_GAP, FROG_RISE, PAN_SPAN,
      }),
      groups: {
        birdCallPlan: covering('birdCallPlan', table(over(birdCallPlan), inputs(SEED_BIRDS)), {
          ...everyCount('whistles', [2, 3, 4, 5]),
          'a whistle slides up': [40, (answer) => answer.call.tones.some(
            (/** @type {any} */ tone) => tone.slideTo > tone.frequency)],
          'a whistle slides down': [40, (answer) => answer.call.tones.some(
            (/** @type {any} */ tone) => tone.slideTo < tone.frequency)],
          'the call is hard to the left': [5, (answer) => answer.call.pan === -1],
        }),
        cricketChirpPlan: covering(
          'cricketChirpPlan', table(over(cricketChirpPlan), inputs(SEED_CRICKETS)),
          everyCount('pulses', [CRICKET_PULSES]),
        ),
        frogCroakPlan: covering(
          'frogCroakPlan', table(over(frogCroakPlan), inputs(SEED_FROGS)),
          everyCount('pulses', [5, 6, 7, 8]),
        ),
      },
    }
  },
}
