// @ts-check

import { createShipCourses, FLEET, STERN_LANTERN } from '../../../renderer/people/ship-courses.js'
import { createSea } from '../../../renderer/sea.js'
import { mulberry32 } from '../../../shared/rng.mjs'
import { createWorldSampler } from '../../../shared/world-sampler.mjs'
import { encodeValue } from '../encode.mjs'
import { between } from '../inputs.mjs'
import { createRulesWorld } from '../rules-world.mjs'

/**
 * The scripted voyages: a seed, the side of the map the manifest is given, in tiles, and
 * the height of its sea, in tiles. The made-up world's own sea is too shallow and too
 * narrow for a ship, so most voyages are over a sea 0.9 tiles higher, which drowns half
 * the map; one is over the world as it is, where no ship is ever found, and one over a
 * sea with so little room that most looks for a ship try every place and find none. On
 * the wide map
 * the avatar can leave a ship far enough behind for it to be dropped; on the made-up
 * world's own 24 tiles nothing is ever that far off.
 */
const VOYAGES = [
  { seed: 2401, side: 24, seaLevel: 0.9, tide: 0 },
  { seed: 2402, side: 480, seaLevel: 0.9, tide: 0.3 },
  { seed: 2403, side: 480, seaLevel: 0.6, tide: -0.2 },
  { seed: 2404, side: 24, seaLevel: 0, tide: 0 },
  { seed: 2405, side: 24, seaLevel: 0.4, tide: 0.1 },
]

/** Frames in each voyage, and how often the ships are recorded, to keep the file small. */
const FRAMES = 2520
const RECORD_EVERY = 36

/**
 * Frame lengths a voyage mixes, in seconds: the usual ones, none, and stalls, which are
 * taken as the longest step.
 */
const FRAME_LENGTHS = [1 / 60, 1 / 30, 0.1, 0.1, 0, 0.5, 2.5]

/** How hard the wind blows: a calm, a breeze, a gale and what the weather never gives. */
const WINDS = [0, 0.3, 1, 1, 1.5]

/** Frames no voyage of the game holds. `[dt, x, y, wind]` each. */
const ODD_FRAMES = [
  [0.5, 3, 4, 1], [0.5, NaN, 4, 1], [0.5, 3, 4, 1], [0.5, 3, Infinity, 1], [0.5, -0, -0, 1],
  [0.5, 3, 4, NaN], [0.5, 3, 4, 1], [0.5, 1e6 + 0.3, -1e6, 1], [0.5, 3, 4, 1],
  [Infinity, 3, 4, 1], [0.5, 3, 4, 1], [NaN, 3, 4, 1], [0.5, 3, 4, 1], [2.5, 3, 4, 1],
]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/people/ship-courses.js',
  tracked: true,
  build() {
    const world = createRulesWorld()
    const sampler = createWorldSampler(world)

    /**
     * Plays frames to the ships of a world.
     *
     * @param {{ side: number, seaLevel: number, tide: number }} voyage - The map's side
     *   and the sea's height the manifest is given, in tiles, and the tide, in meters.
     * @param {number[][]} frames - `[dt, x, y, wind]` for each frame.
     * @param {number} every - Records the ships after one frame in this many.
     * @returns {{ args: unknown[], result: unknown, launched: number, dropped: number,
     *   turning: number, wakes: number, full: number, firstAt: number }} The voyage and
     *   its frames; after each frame the points its wakes spread from, as `[x, z]`, and
     *   after each recorded one every ship as
     *   `[id, x, y, heading, helm, trail, px, py, pz, pitch, roll]`. Then how many ships
     *   appeared, how many were dropped, in how many frames a ship was turning from a
     *   shoal, how many rings of wake were left, in how many frames the fleet was full,
     *   and the frame in which the first ship appeared.
     */
    const play = (voyage, frames, every) => {
      const manifest = {
        ...world.manifest, widthTiles: voyage.side, heightTiles: voyage.side,
        seaLevel: voyage.seaLevel,
      }
      const sea = createSea(manifest)
      const courses = createShipCourses(manifest, sampler)
      const seen = new Set()
      /** @type {Map<number, number>} */
      let headings = new Map()
      let dropped = 0
      let turning = 0
      let wakes = 0
      let full = 0
      let firstAt = -1

      sea.tide = voyage.tide

      const recorded = frames.map(([dt, x, y, wind], at) => {
        // The sea's clock runs on by each frame's length before the frame.
        sea.seconds += dt

        const now = courses(dt, x, y, wind, sea)

        dropped += [...headings.keys()].filter((id) =>
          !now.ships.some((ship) => ship.id === id)).length
        turning += now.ships.some((ship) =>
          headings.has(ship.id) && headings.get(ship.id) !== ship.heading)
          ? 1
          : 0
        headings = new Map(now.ships.map((ship) => [ship.id, ship.heading]))
        now.ships.forEach((ship) => seen.add(ship.id))
        wakes += now.wakes.length
        full += now.ships.length === FLEET ? 1 : 0
        firstAt = firstAt < 0 && now.ships.length > 0 ? at : firstAt

        return [
          now.wakes.map((wake) => [...wake]),
          at % every === 0
            ? now.ships.map((ship) => [
              ship.id, ship.x, ship.y, ship.heading, ship.helm, ship.trail, ship.px, ship.py,
              ship.pz, ship.pitch, ship.roll,
            ])
            : null,
        ]
      })

      return {
        args: /** @type {unknown[]} */ (encodeValue(
          [voyage.side, voyage.seaLevel, voyage.tide, frames, every],
        )),
        result: encodeValue(recorded),
        launched: seen.size,
        dropped,
        turning,
        wakes,
        full,
        firstAt,
      }
    }

    /**
     * Scripts a voyage: the avatar drifts along, the wind rises and falls, and now and
     * then the avatar is a long way off at once.
     *
     * @param {number} seed - Seed of the script.
     * @returns {number[][]} `[dt, x, y, wind]` for each frame.
     */
    const script = (seed) => {
      const random = mulberry32(seed)
      let x = between(random, -30, 30)
      let y = between(random, -30, 30)
      let wind = 1

      return Array.from({ length: FRAMES }, () => {
        const dt = FRAME_LENGTHS[Math.floor(random() * FRAME_LENGTHS.length)]

        if (random() < 0.008) {
          // Far enough to leave every ship behind, or only those on the far side.
          x += [-230, 120, 200, 100, 100][Math.floor(random() * 5)]
          y += [-180, 95, 0, 0][Math.floor(random() * 4)]
        }

        x += between(random, -0.05, 0.1)
        y += between(random, -0.1, 0.05)
        wind = random() < 0.03 ? WINDS[Math.floor(random() * WINDS.length)] : wind

        return [dt, x, y, wind]
      })
    }

    const voyages = VOYAGES.map((voyage) => play(voyage, script(voyage.seed), RECORD_EVERY))
    const [home, wide, , dry, narrow] = voyages

    if (home.launched < FLEET || home.full < 100 || home.turning < 50 || home.wakes < 100
      || wide.dropped < 3 || wide.launched < FLEET + 3 || dry.launched !== 0
      || narrow.firstAt < 30) {
      throw new Error(`ships: at home ${home.launched} appear, the fleet is full for ${
        home.full} frames, one turns in ${home.turning} and ${home.wakes} rings are left; on `
      + `the wide map ${wide.launched} appear and ${wide.dropped} are dropped; ${
        dry.launched} appear on a sea too shallow to sail; on a sea with little room the `
      + `first appears in frame ${narrow.firstAt}`)
    }

    return {
      constants: encodeValue({ FLEET, STERN_LANTERN: [...STERN_LANTERN] }),
      groups: {
        voyages: voyages.map(({ args, result }) => ({ args, result })),
        oddVoyages: [play(VOYAGES[0], ODD_FRAMES, 1)].map(({ args, result }) =>
          ({ args, result })),
      },
    }
  },
}
