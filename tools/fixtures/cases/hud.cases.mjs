// @ts-check

import {
  clockText, createHudText, modeText, WRITE_EVERY_MS,
} from '../../../renderer/hud-text.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { NO_LENGTHS } from '../frame-lengths.mjs'
import { between, cross } from '../inputs.mjs'
import { table } from '../table.mjs'
import { mulberry32 } from '../../../shared/rng.mjs'

/** Seeds for each scripted run. */
const SEED_RUNS = [3202, 3203, 3204, 3205, 3206]

/** Frames in each scripted run. */
const FRAMES = 160

/**
 * Hours of the day: its ends, a minute either side of an hour, the last instant of a
 * minute, and what is not an hour at all.
 */
const HOURS = [
  0, 24, 7, 7.083333333333333, 9.999999999999998, 12.5, 23.983333333333334, 23.999999, 0.016,
  1 / 60, 59 / 60, -0.5, 25.75, 100, NaN, Infinity, -Infinity, -0,
]

/** A made-up world's landmarks, in tiles, on a map 256 tiles each way. */
const LANDMARKS = [
  { name: 'Aldermere', x: 40.5, y: 60.5, model: 'town' },
  { name: 'Quillhaven', x: 254.5, y: 3.5, model: 'village' },
  { name: 'The Old Shrine', x: 128, y: 128, model: 'shrine' },
]

/** What the weather, the ground and the prompts can be. */
const WEATHERS = ['clear', 'rain', 'snow', 'storm']
const NOTICES = ['', '', 'too steep', 'the water is too deep']
const PROMPTS = ['', '', 'Press E to enter Aldermere', '“Fair day to you, traveller.”']

/**
 * Runs the readout through a script of frames and records what it wrote in each.
 *
 * @param {number} seed - Seed of the script.
 * @param {typeof LANDMARKS} landmarks - The world's landmarks.
 * @param {number} longest - The longest frame, in milliseconds.
 * @param {number} [steady] - A frame length every frame has, in milliseconds, if not 0.
 * @returns {{ args: unknown[], result: unknown }} The script, and for each frame the new
 *   text of the readout, or `null` where it was left as it was, with the smoothed frame
 *   time after it.
 */
function run(seed, landmarks, longest, steady = 0) {
  const random = mulberry32(seed)
  const manifest = { widthTiles: 256, heightTiles: 256, landmarks }
  const steps = []
  const written = []
  let terrain = 'grass'
  const hud = createHudText(manifest, 'webgpu', () => terrain)

  for (let frame = 0; frame < FRAMES; frame++) {
    const pick = (/** @type {string[]} */ list) => list[Math.floor(random() * list.length)]
    const drawn = between(random, 1, longest)
    // Now and then a length no clock should give, which is left out of the frame time.
    const frameMs = steady
      || (frame === 3 ? 0 : frame % 23 === 7 ? NO_LENGTHS[(frame >> 3) % NO_LENGTHS.length] : drawn)
    // Mostly near the first landmark or across the seam from the second; sometimes far.
    const about = random() < 0.4 ? [40.5, 60.5] : random() < 0.6 ? [-1, 2] : [150, 300]
    const avatar = {
      x: about[0] + between(random, -6, 6),
      y: about[1] + between(random, -6, 6),
      speed: random() < 0.2 ? 0 : between(random, 0, 9),
      flying: random() < 0.15,
      submerged: random() < 0.15,
      swimming: random() < 0.3,
      notice: pick(NOTICES),
    }
    const scene = {
      prompt: pick(PROMPTS),
      indoors: random() < 0.2 ? 'town › cottage' : '',
      weather: pick(WEATHERS),
      hour: between(random, 0, 24),
      ground: random() < 0.2 ? 'sea ice' : undefined,
    }
    const view = pick(['4', '11', '64', '10.5', '3.5']) === '4' ? 4 : between(random, 3, 70)

    terrain = pick(['grass', 'forest', 'road', 'shallows'])
    steps.push([frameMs, avatar, view, scene, terrain])
    written.push([hud.update(frameMs, /** @type {any} */ (avatar), view, scene), hud.frameMs()])
  }

  return {
    args: /** @type {unknown[]} */ (encodeValue([manifest, 'webgpu', steps])),
    result: encodeValue(written),
  }
}

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/hud-text.js',
  tracked: true,
  build() {
    const text = (/** @type {any} */ entry) => entry.result.map((/** @type {any} */ row) => row[0])

    return {
      constants: { WRITE_EVERY_MS },
      groups: {
        clockText: table(clockText, HOURS.map((hour) => [hour])),
        modeText: table(
          (/** @type {boolean} */ flying, /** @type {boolean} */ submerged,
            /** @type {boolean} */ swimming) => modeText({ flying, submerged, swimming }),
          cross([true, false], [true, false], [true, false]),
        ),
        runs: covering('runs', [
          run(SEED_RUNS[0], LANDMARKS, 40),
          run(SEED_RUNS[1], LANDMARKS, 250),
          run(SEED_RUNS[2], LANDMARKS.slice(0, 1), 90),
          // A world with no landmarks has no place to name.
          run(SEED_RUNS[3], [], 120),
          // Two landmarks at one place: the first is the one named. Frames that add up
          // to exactly the time between writes.
          run(SEED_RUNS[4], [...LANDMARKS, { ...LANDMARKS[0], name: 'Aldermere Twin' }], 0, 50),
        ], {
          'the readout is left as it was in some frames': [2, (_, args) =>
            args.length > 0 && _.some((/** @type {any} */ row) => row[0] === null)],
          'the avatar is at a landmark': [2, (result) => text({ result }).some((
            /** @type {string | null} */ line) => line?.startsWith('str:Aldermere\n'))],
          'the nearest landmark is some way off': [2, (result) => text({ result }).some((
            /** @type {string | null} */ line) => /^str:\S+ is \d+ tiles away\n/.test(line ?? ''))],
          'the avatar is indoors': [3, (result) => text({ result }).some((
            /** @type {string | null} */ line) => line?.includes('inside   town'))],
          'there is no landmark to name': [1, (result) => text({ result }).some((
            /** @type {string | null} */ line) => line?.startsWith('str:tile  '))],
        }),
      },
    }
  },
}
