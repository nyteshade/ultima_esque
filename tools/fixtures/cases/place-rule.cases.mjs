// @ts-check

import {
  createTrail, doorAt, doorwayOf, pathOf, personAt, talkKey, useOf,
} from '../../../renderer/place-rule.js'
import { covering } from '../coverage.mjs'
import { encodeValue } from '../encode.mjs'
import { between, cross, seeded } from '../inputs.mjs'
import { table } from '../table.mjs'

/** Seeds for the drawn places, one per group. */
const SEED_DOORWAYS = 5151
const SEED_ROOMS = 5152

/** How many drawn places each group adds. */
const DRAWN = 200

/** Side of the made-up map, in tiles. */
const TILES = 24

/**
 * Landmarks, as the manifest lists them: one that cannot be entered listed first on the
 * same spot as one that can, one hard against the map's corner (reached across both
 * seams), one with no girth, two whose entrances overlap, of which the first listed is
 * the one found, and one whose entrance reaches exactly one tile.
 */
const LANDMARKS = [
  { x: 6.5, y: 6.5, collisionRadiusTiles: 0.42, enterable: false },
  { x: 6.5, y: 6.5, collisionRadiusTiles: 0.42, enterable: true },
  { x: 0.25, y: 23.75, collisionRadiusTiles: 0.3, enterable: true },
  { x: 15.5, y: 9.5, collisionRadiusTiles: 0, enterable: true },
  { x: 16.5, y: 9.5, collisionRadiusTiles: 0.6, enterable: true },
  { x: 20.5, y: 20.5, collisionRadiusTiles: 0.42, enterable: false },
  { x: 3.5, y: 14.5, collisionRadiusTiles: 0.2, enterable: true },
]

/**
 * Places exactly as far from the last landmark as its entrance reaches, a whole tile,
 * which is not at it, and the next number nearer, which is.
 */
const ON_THE_REACH = [
  [4.5, 14.5], [2.5, 14.5], [3.5, 15.5], [3.5, 13.5], [4.499999999999999, 14.5],
]

/**
 * How far from a landmark the avatar stands, as a share of the reach of its entrance: on
 * the spot, a hair inside the reach, on it and a hair outside.
 */
const SHARES = [0, 0.5, 0.999999, 1, 1.000001, 1.5]

/** Ways to stand off from a landmark, as `[east, south]` of a unit step. */
const WAYS = [[1, 0], [0, -1], [-0.6, 0.8]]

/** Whole maps away the avatar may be, as `[across, down]`: coordinates need not wrap. */
const MAPS_AWAY = [[0, 0], [1, 0], [0, -1], [-2, 3]]

/**
 * The doors of each made-up place: none, one way out, a gate with two houses, and a wide
 * door with someone standing two meters from it.
 */
const DOORS = [
  [],
  [{ x: 0, z: 4.5, r: 1.2, to: null }],
  [
    { x: 0, z: 12, r: 1.6, to: null }, { x: -5, z: 2, r: 1.1, to: 'cottage@7@temperate' },
    { x: -4.2, z: 2.6, r: 1.1, to: 'inn@9@temperate' },
  ],
  [{ x: 0, z: 0, r: 3, to: null }],
]

/** The people of each made-up place: none, one by the door, and a guard by the gate. */
const PEOPLE = [
  [],
  [{ x: 0.5, z: 3.9 }, { x: -2, z: -2 }],
  [{ x: 1.2, z: 11.5 }, { x: 1.5, z: 11.6 }, { x: -6, z: 2 }],
  [{ x: 2, z: 0 }],
]

/**
 * Places to stand in the last room: exactly between the door and the person, where the
 * door has it, and a hair to either side.
 */
const BETWEEN = [[1, 0], [1.0000000000000002, 0], [0.9999999999999999, 0], [1, 0.5]]

/** Places to stand that no room holds: not a number and endless. */
const ODD_SPOTS = [[NaN, 0], [0, NaN], [Infinity, 0], [0, -Infinity]]

/** @type {import('../fixture-source.mjs').FixtureSource} */
export default {
  module: 'renderer/place-rule.js',
  tracked: true,
  build() {
    const manifest = { widthTiles: TILES, heightTiles: TILES, landmarks: LANDMARKS }
    const near = LANDMARKS.flatMap((landmark) =>
      cross(SHARES, WAYS, MAPS_AWAY).map(([share, way, maps]) => {
        const reach = (landmark.collisionRadiusTiles + 0.8) * /** @type {number} */ (share)
        const [east, south] = /** @type {number[]} */ (way)
        const [across, down] = /** @type {number[]} */ (maps)

        return [
          landmark.x + east * reach + across * TILES, landmark.y + south * reach + down * TILES,
          false,
        ]
      }))
    const spots = [
      ...DOORS.flat().flatMap((door) => cross(SHARES, WAYS).map(([share, way]) => {
        const [east, south] = /** @type {number[]} */ (way)

        return [door.x + east * door.r * /** @type {number} */ (share),
          door.z + south * door.r * /** @type {number} */ (share)]
      })),
      ...PEOPLE.flat().flatMap((person) => cross(SHARES, WAYS).map(([share, way]) => {
        const [east, south] = /** @type {number[]} */ (way)

        return [person.x + east * 2.1 * /** @type {number} */ (share),
          person.z + south * 2.1 * /** @type {number} */ (share)]
      })),
      ...ODD_SPOTS,
      ...seeded(SEED_ROOMS, DRAWN, (random) => [between(random, -8, 8), between(random, -4, 14)]),
    ]
    const rooms = [
      ...cross([0, 1, 2, 3], spots).map(([room, spot]) =>
        [room, .../** @type {number[]} */ (spot)]),
      ...BETWEEN.map((spot) => [3, ...spot]),
    ]
    const index = (/** @type {unknown[]} */ list, /** @type {unknown} */ found) =>
      (found === undefined ? null : list.indexOf(found))

    return {
      tiles: TILES,
      landmarks: encodeValue(LANDMARKS),
      doors: encodeValue(DOORS),
      people: encodeValue(PEOPLE),
      groups: {
        // A landmark, a door or a person found is written as its place in its list.
        doorwayOf: covering('doorwayOf', table(
          (x, y, flying) => index(LANDMARKS, doorwayOf(
            manifest, (/** @type {any} */ landmark) => landmark.enterable, x, y, flying,
          )),
          [
            ...near,
            ...ON_THE_REACH.map((spot) => [...spot, false]),
            ...near.filter((_, at) => at % 9 === 0).map(([x, y]) => [x, y, true]),
            ...ODD_SPOTS.map((spot) => [...spot, false]),
            ...seeded(SEED_DOORWAYS, DRAWN, (random) =>
              [between(random, -TILES, 2 * TILES), between(random, -TILES, 2 * TILES), false]),
          ],
        ), {
          'the avatar is at no entrance': [100, (found) => found === null],
          'the second of two on one spot is the one entered': [20, (found) => found === 1],
          'an entrance is reached across the seams': [10, (found, [x, y]) =>
            found === 2 && (x > TILES / 2 || y < TILES / 2)],
          'the first of two overlapping entrances is found': [3, (found, [x]) =>
            found === 3 && x % TILES > 16],
          'nothing is entered from the air': [10, (found, [, , flying]) =>
            flying && found === null],
          'the avatar is exactly at the end of the reach': [4, (found, [x, y]) =>
            found === null && Math.hypot(3.5 - x, 14.5 - y) === 1],
          'the avatar is a hair inside the reach': [1, (found) => found === 6],
        }),
        doorAt: covering('doorAt', table(
          (room, x, z) => index(DOORS[room], doorAt(DOORS[room], x, z)),
          rooms,
        ), {
          'no door is at hand': [100, (found) => found === null],
          'the way out is at hand': [30, (found) => found === 0],
          'the first of two doors side by side is found': [10, (found, [room, x, z]) =>
            found === 1 && room === 2 && Math.hypot(-4.2 - x, 2.6 - z) < 1.1],
        }),
        personAt: covering('personAt', table(
          (room, x, z) => index(PEOPLE[room], personAt(PEOPLE[room], DOORS[room], x, z)),
          rooms,
        ), {
          'nobody is near': [100, (found) => found === null],
          'the door and the person are as near as each other': [1, (found, [room, x, z]) =>
            found === null && room === 3 && x === 1 && z === 0],
          'someone is spoken to with a door at hand': [10, (found, [room, x, z]) =>
            found !== null && doorAt(DOORS[room], x, z) !== undefined],
          'a door at hand is nearer than the person': [10, (found, [room, x, z]) =>
            found === null && doorAt(DOORS[room], x, z) !== undefined
            && PEOPLE[room].some((/** @type {any} */ person) =>
              Math.hypot(person.x - x, person.z - z) < 2.1)],
        }),
        noRoom: table((x, z) => [
          doorAt(undefined, x, z) ?? null, personAt(undefined, undefined, x, z) ?? null,
          index(PEOPLE[1], personAt(PEOPLE[1], undefined, x, z)),
        ], spots.slice(0, 40)),
        talkKey: table((x, z) => talkKey({ x, z }), spots.slice(0, 120)),
        // What is at hand is written as: no door, the way out, a door further in; and
        // whether there is a person, the state of the sky, and an entrance.
        useOf: table(
          (inside, door, person, air, landmark) => useOf(
            inside, [undefined, { to: null }, { to: 'inn@9@temperate' }][door],
            person ? {} : undefined, air ? {} : undefined, landmark ? {} : undefined,
          ),
          cross([true, false], [0, 1, 2], [true, false], [true, false], [true, false]),
        ),
        pathOf: table(pathOf, [
          [[], undefined], [[], 'Town'], [['Town'], 'Cottage'], [['Cave', 'Cave, level 2'], 'Deep'],
          [['Town'], undefined], [[], ''],
        ]),
        // One walk in and out of nested places: each step is `[place entered from, x, z]`
        // to go in (0 for out in the world) or nothing to come back out, and the answer
        // is what coming back out gave and the places then passed through.
        trail: table((steps) => {
          /** @type {ReturnType<typeof createTrail<number>>} */
          const trail = createTrail()

          return steps.map((/** @type {number[] | null} */ step) => {
            const back = step ? trail.enter(step[0] || null, step[1], step[2]) : trail.leave()

            return { back: back ?? null, places: trail.places() }
          })
        }, [
          [[]],
          [[null, null]],
          [[[0, 3, 4], null, null]],
          [[[0, 3, 4], [1, 2.5, -7.25], [2, 0, 0.1], null, null, null, null]],
          [[[1, 1, 1], null, [1, -1, -1], [5, 9, 9.4], null, [5, 0, -0.6], null, null]],
        ]),
      },
    }
  },
}
