// @ts-check

import { LONGEST_STEP } from '../../../renderer/frame-step.js'
import {
  ASLEEP_LEAN, ASLEEP_LIFT, CAMPERS, CLOAKS, COMPANY, createRoadWalkers, HAIR, HOSE,
} from '../../../renderer/people/road-walkers.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { nearestWrappedDelta } from '../../../shared/wrap.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { createRulesWorld } from '../rules-world.mjs'

/**
 * The scripted journeys: a seed, the side of the map the manifest is given, in tiles,
 * how the roads are laid (see `ROADS`: the made-up world has few roads of its own, in ones
 * and twos, and no bridge at all), and whether the journey starts by day (1) or by night
 * (0). On the wide map the avatar can leave a traveller
 * far enough behind to be dropped; on the made-up world's own 24 tiles nobody is ever
 * that far off.
 */
const JOURNEYS = [
  { seed: 2501, side: 24, roads: 'paved', day: 1 },
  { seed: 2502, side: 480, roads: 'paved', day: 1 },
  { seed: 2503, side: 24, roads: 'plain', day: 1 },
  { seed: 2504, side: 24, roads: 'paved', day: 0 },
  { seed: 2505, side: 24, roads: 'sparse', day: 1 },
]

/**
 * What each way of laying the roads makes of the made-up world's terrains: `paved` makes
 * its meadows road and its fields bridge, `plain` leaves it its own few roads, and
 * `sparse` makes road of its four tiles of hills alone, so that most looks for a
 * traveller try every tile they may and find none.
 */
const ROADS = /** @type {Record<string, Record<string, string>>} */ ({
  paved: { grass: 'road', farmland: 'bridge' },
  plain: {},
  sparse: { hills: 'road', road: 'track' },
})

/**
 * Frames between one look for a new traveller and the next, at the longest step a frame
 * is taken to last: a look every second and a half.
 */
const LOOK_FRAMES = 16

/**
 * A dusk at which the roads thin, and a hair before it, each held for as many frames as
 * would fill the roads: at the dusk itself only the few who camp are looked for.
 * `[dt, x, y, day, abed, fall]` each.
 */
const THINNING = [0.4, 0.4000000000000001].map((day) =>
  Array.from({ length: 16 * LOOK_FRAMES }, () => [LONGEST_STEP, 3.5, 4.5, day, 0, 0]))

/**
 * Stands on roads so sparse that most looks for a traveller find none, from each of
 * several places, a look every frame: after a look that tried every tile it may, the
 * next carries on where it stopped, so how many tiles a look tries shows in the frame a
 * traveller appears in. A look comes every `LOOK_FRAMES` frames.
 * `[dt, x, y, day, abed, fall]` each.
 */
const WAITING = [[3.5, 4.5], [10.2, 7.7], [15.5, 20.5], [-8.3, 30.1], [22.9, 1.2], [40.4, -17.6]]
  .map(([x, y]) =>
    Array.from({ length: 45 * LOOK_FRAMES }, () => [LONGEST_STEP, x, y, 1, 0, 0]))


/**
 * A frame is never taken to last longer than the longest step, a tenth of a second, so a
 * day on the road takes this many times the frames it would at the lengths scripted.
 */
const SLOWER = 6

/** Frames in each journey, and how often the travellers are recorded, to keep the file small. */
const FRAMES = 520 * SLOWER
const RECORD_EVERY = 8 * SLOWER

/**
 * Frame lengths a journey mixes, in seconds: the usual ones, none, stalls, which are taken
 * as the longest step, and one that is not a number, which is taken as none.
 */
const FRAME_LENGTHS = [1 / 60, 1 / 30, 0.1, 0.1, 0.1, 0.25, 0, 1.2, 4, NaN]

/**
 * How much daylight there is as a day goes round, as `[daylight, frames]`: full day, the
 * lines the roads thin at (0.4), travellers camp at (0.3) and those without a fire go in
 * at (0.25), each with a hair either side, night, and the morning after. A journey that
 * starts at night starts `NIGHT_STARTS` frames in.
 */
const DAY = [
  [1, 200], [0.4000000000000001, 6], [0.4, 6], [0.35, 10], [0.30000000000000004, 6], [0.3, 6],
  [0.29999999999999993, 10], [0.27, 10], [0.25, 6], [0.24999999999999997, 10], [0.1, 20],
  [0, 120], [0.2, 10], [0.28, 20], [0.5, 20], [1, 60],
]
const NIGHT_STARTS = 290 * SLOWER

/** `DAY` frame by frame. */
const DAYLIGHT = DAY.flatMap(([day, frames]) =>
  Array.from({ length: frames * SLOWER }, () => day))

/** How much of everyone is abed: nobody, the line a camper sleeps from, a hair over, all. */
const ABED = [0, 0.5, 0.5000000000000001, 1]

/** Frames no journey of the game holds. `[dt, x, y, day, abed, fall]` each. */
const ODD_FRAMES = [
  [1.5, 3, 4, 1, 0, 0], [1.5, 3, 4, 1, 0, 0], [0.5, NaN, 4, 1, 0, 0], [0.5, 3, 4, 1, 0, 0],
  [0.5, 3, Infinity, 1, 0, 0], [0.5, -0, -0, 1, 0, 0], [0.5, 3, 4, NaN, 0, 0],
  [0.5, 3, 4, 0.1, NaN, 0], [0.5, 3, 4, 0.1, 1, NaN], [0.5, 1e6 + 0.3, -1e6, 1, 0, 0],
  [0.5, 3, 4, 1, 0, 0], [Infinity, 3, 4, 1, 0, 0], [0.5, 3, 4, 1, 0, 0], [NaN, 3, 4, 1, 0, 0],
  [0.5, 3, 4, 1, 0, 0], [0.5, 3, 4, 0, 1, 1],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/people/road-walkers.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)
    const groundAt = (/** @type {number} */ x, /** @type {number} */ y) => sampler.heightAt(x, y)
    const manifestOf = (/** @type {{ side: number, roads: string }} */ journey) => ({
      ...world.manifest,
      widthTiles: journey.side,
      heightTiles: journey.side,
      terrains: world.manifest.terrains.map((/** @type {{ id: string }} */ terrain) =>
        ({ id: ROADS[journey.roads][terrain.id] ?? terrain.id })),
    })

    /**
     * Plays a journey: frames given, or scripted as it goes, the avatar making now and
     * then for the nearest traveller to hail them.
     *
     * @param {{ seed: number, side: number, roads: string, day: number }} journey - The
     *   journey.
     * @param {number[][] | null} given - `[dt, x, y, day, abed, fall]` for each frame, or
     *   `null` to script them.
     * @param {number} every - Records the travellers after one frame in this many.
     * @returns {{ args: unknown[], result: unknown, tally: Record<string, number> }} The
     *   journey and its frames; after each frame who is near the avatar, as `[x, y]` or
     *   `null`, how loud the nearest fire is there, and after each recorded frame every
     *   traveller. Then how often each thing a journey is meant to hold happened.
     */
    const play = (journey, given, every) => {
      const script = mulberry32(journey.seed)
      const walkers = createRoadWalkers(manifestOf(journey), sampler, groundAt)
      const frames = []
      const recorded = []
      const tally = {
        met: 0, mules: 0, gone: 0, wentIn: 0, fires: 0, asleep: 0, hailed: 0, turnedBack: 0,
        heard: 0, crowded: 0, nightCrowd: 0,
      }
      /** @type {import('../../../renderer/people/road-walkers.js').Walker[]} */
      let out = []
      /** @type {Map<number, string>} */
      let before = new Map()
      const seen = new Set()
      let x = 3.5
      let y = 4.5
      let { day } = journey
      let abed = 0
      let fall = 0

      for (let frame = 0; frame < (given ? given.length : FRAMES); frame++) {
        let dt = FRAME_LENGTHS[Math.floor(script() * FRAME_LENGTHS.length)]

        if (given) {
          [dt, x, y, day, abed, fall] = given[frame]
        }
        else {
          const nearest = [...out].sort((a, b) =>
            Math.hypot(a.x - x, a.y - y) - Math.hypot(b.x - x, b.y - y))[0]

          if (journey.side > 24 && script() < 0.006) {
            x += [200, -130][Math.floor(script() * 2)]
          }
          else if (nearest && frame % 120 < 100) {
            // Up to the nearest traveller, to hail them, and by night to hear their fire.
            const away = Math.hypot(nearest.x - x, nearest.y - y)
            const stride = Math.min(Math.max(away - 0.1, 0), 0.5)

            x += away > 0 ? (nearest.x - x) / away * stride : 0
            y += away > 0 ? (nearest.y - y) / away * stride : 0
          }
          else {
            x += between(script, -0.03, 0.05)
            y += between(script, -0.05, 0.03)
          }

          day = DAYLIGHT[(frame + (journey.day === 1 ? 0 : NIGHT_STARTS)) % DAYLIGHT.length]
          abed = script() < 0.03 ? ABED[Math.floor(script() * ABED.length)] : abed
          fall = script() < 0.03 ? [0, 0.4, 1][Math.floor(script() * 3)] : fall
        }

        frames.push([dt, x, y, day, abed, fall])
        out = walkers.update(dt, x, y, day, abed, fall)

        const near = walkers.near(x, y)
        const heard = walkers.fireside(x, y)

        for (const [id, was] of before) {
          if (!out.some((walker) => walker.id === id)) {
            tally[was === 'far' ? 'gone' : 'wentIn']++
          }
        }

        for (const walker of out) {
          tally.met += seen.has(walker.id) ? 0 : 1
          tally.mules += !seen.has(walker.id) && walker.mule ? 1 : 0
          tally.asleep += walker.asleep ? 1 : 0
          // At a dead end the tile made for is the tile just left: the same one.
          tally.turnedBack += walker.to === walker.from && seen.has(walker.id) ? 1 : 0
          seen.add(walker.id)
        }

        tally.fires = Math.max(tally.fires, out.filter((walker) => walker.fire).length)
        tally.crowded = Math.max(tally.crowded, out.length)
        tally.nightCrowd = Math.max(tally.nightCrowd, day === 0 ? out.length : 0)
        tally.hailed += near && day >= 0.3 ? 1 : 0
        tally.heard += heard > 0 && heard < 1 ? 1 : 0
        before = new Map(out.map((walker) => [walker.id, Math.hypot(
          nearestWrappedDelta(walker.x, x, journey.side),
          nearestWrappedDelta(walker.y, y, journey.side),
        ) > 60 ? 'far' : 'near']))

        recorded.push([
          near ? [near.x, near.y] : null,
          heard,
          frame % every === 0
            ? out.map((walker) => [
              walker.id, Object.values(walker.look), walker.x, walker.y, walker.from, walker.to,
              walker.pace, walker.turn, walker.px, walker.py, walker.pz, walker.speed,
              walker.seated, walker.asleep,
              walker.fire && [walker.fire.burning, walker.fire.x, walker.fire.y, walker.fire.z,
                walker.fire.light, walker.fire.flame],
              walker.mule && Object.values(walker.mule),
            ])
            : null,
        ])
      }

      return {
        args: /** @type {unknown[]} */ (encodeValue(
          [journey.side, Object.entries(ROADS[journey.roads]), frames, every],
        )),
        result: encodeValue(recorded),
        tally,
      }
    }

    const journeys = JOURNEYS.map((journey) => play(journey, null, RECORD_EVERY))
    const [home, wide, unpaved, night, sparse] = journeys.map((journey) => journey.tally)
    const [thinned, unthinned] = THINNING.map((frames) => play(JOURNEYS[0], frames, 1))
    const short = [
      home.met < COMPANY + 4, home.crowded < COMPANY, home.mules < 2, home.wentIn < 3,
      home.fires < CAMPERS, home.asleep < 20, home.hailed < 20, home.turnedBack < 3,
      home.heard < 10, wide.gone < 3, unpaved.met < 1, night.nightCrowd !== CAMPERS,
      night.fires < CAMPERS, sparse.met < 1,
      thinned.tally.crowded !== CAMPERS, unthinned.tally.crowded !== COMPANY,
    ]

    if (short.some(Boolean)) {
      throw new Error(`travellers: too little happens (${short.map(Number).join('')}): ${
        JSON.stringify({ home, wide, unpaved, night, sparse })}`)
    }

    return {
      constants: encodeValue({
        COMPANY, CAMPERS, CLOAKS: [...CLOAKS], HOSE, HAIR: [...HAIR], ASLEEP_LIFT, ASLEEP_LEAN,
      }),
      groups: {
        journeys: journeys.map(({ args, result }) => ({ args, result })),
        oddJourneys: [play(JOURNEYS[0], ODD_FRAMES, 1), thinned, unthinned].map(
          ({ args, result }) => ({ args, result })),
        waits: WAITING.map((frames) => play(JOURNEYS[4], frames, 9 * LOOK_FRAMES)).map(
          ({ args, result }) => ({ args, result })),
      },
    }
  },
}
